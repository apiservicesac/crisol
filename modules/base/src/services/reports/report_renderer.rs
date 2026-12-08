use crisol_core::{CodeTerm, CrisolError};
use crisol_orm::{Environment, OrmError, PdfDocument};
use crisol_qweb::{QwebRecords, QwebScope, QwebValue, ValueDisplay};
use crisol_security::UserContextLoader;
use crisol_transport::PdfMerger;

use crate::models::ReportAction;
use crate::services::{
    QwebRendering, ReportAttachments, ReportDefinition, ReportHtmlParts, ReportOutput, ReportPaper,
};

/// Prints records with a report (Odoo's `_render_qweb_html` and
/// `_render_qweb_pdf`): the report's template renders each record, a PDF
/// engine prints it with its layout's header and footer on every page, and
/// the documents are joined. Records are read with the user's rights, who
/// must be allowed to `print` them and to belong to the report's groups.
pub struct ReportRenderer;

impl ReportRenderer {
    pub const HTML: &'static str = "html";
    pub const PDF: &'static str = "pdf";
    pub const HTML_MIMETYPE: &'static str = "text/html";
    pub const PDF_MIMETYPE: &'static str = "application/pdf";
    pub const PRINT: &'static str = "print";
    pub const DOCTYPE: &'static str = "<!DOCTYPE html>";
    pub const NO_ENGINE: CodeTerm = CodeTerm::new(
        "base",
        "No PDF engine is configured: install Paper Muncher or give its path with \
         --paper-muncher-path (or print as HTML).",
        file!(),
    );
    pub const OTHER_ENGINE: CodeTerm = CodeTerm::new(
        "base",
        "The report needs the %s PDF engine, but the server runs %s.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 2] = [Self::NO_ENGINE, Self::OTHER_ENGINE];
    const HTML_ROOT: &'static str = "<html";

    pub async fn render(
        environment: &mut Environment,
        reference: &str,
        ids: &[i64],
        converter: &str,
    ) -> Result<ReportOutput, OrmError> {
        let report = ReportDefinition::load(environment, reference).await?;
        Self::check_access(environment, &report, ids).await?;
        let (content, mimetype) = match converter {
            Self::HTML => (
                Self::page(Self::html(environment, &report, ids).await?).into_bytes(),
                Self::HTML_MIMETYPE,
            ),
            Self::PDF => (
                Self::pdf(environment, &report, ids).await?,
                Self::PDF_MIMETYPE,
            ),
            other => {
                return Err(CrisolError::Validation(format!(
                    "Reports print as html or pdf, not {other}."
                ))
                .into());
            }
        };
        Ok(ReportOutput {
            content,
            mimetype: mimetype.to_owned(),
            filename: format!(
                "{}.{converter}",
                Self::filename(environment, &report, ids).await?
            ),
        })
    }

    /// The report's HTML for the records: its template with `docs`,
    /// `doc_ids`, `doc_model` and `report_type`.
    pub async fn html(
        environment: &mut Environment,
        report: &ReportDefinition,
        ids: &[i64],
    ) -> Result<String, OrmError> {
        let docs = QwebRecords::new(&report.model, ids.to_vec());
        let report_type = if report.is_pdf() {
            Self::PDF
        } else {
            Self::HTML
        };
        let scope = QwebScope::new()
            .with("docs", QwebValue::Records(docs.clone()))
            .with(
                "doc_ids",
                QwebValue::list(ids.iter().map(|id| QwebValue::Integer(*id)).collect()),
            )
            .with("doc_model", QwebValue::from(report.model.as_str()))
            .with("report_type", QwebValue::from(report_type));
        QwebRendering::render(environment, &report.report_name, scope, &[docs]).await
    }

    /// A report rendered as a whole page gets its doctype, which templates
    /// cannot write, so browsers lay it out in standards mode.
    fn page(html: String) -> String {
        match html.trim_start().starts_with(Self::HTML_ROOT) {
            true => format!("{}{}", Self::DOCTYPE, html.trim_start()),
            false => html,
        }
    }

    /// One PDF per record (reloaded from its attachment when the report
    /// says so, saved as one when it keeps them), joined in order.
    async fn pdf(
        environment: &mut Environment,
        report: &ReportDefinition,
        ids: &[i64],
    ) -> Result<Vec<u8>, OrmError> {
        let engine = environment
            .services()
            .pdf_engine
            .clone()
            .ok_or_else(|| CrisolError::Validation(environment.translate(&Self::NO_ENGINE)))?;
        if let Some(wanted) = report.engine()
            && wanted != engine.name()
        {
            return Err(CrisolError::Validation(
                environment
                    .translate(&Self::OTHER_ENGINE)
                    .replacen("%s", wanted, 1)
                    .replacen("%s", engine.name(), 1),
            )
            .into());
        }
        let paper = ReportPaper::of(environment, report.paperformat_id).await?;
        let mut documents = Vec::with_capacity(ids.len());
        for id in ids {
            let attachment = ReportAttachments::name(environment, report, *id).await?;
            if let Some(name) = attachment.as_deref()
                && report.attachment_use
                && let Some(content) =
                    ReportAttachments::find(environment, &report.model, *id, name).await?
            {
                documents.push(content);
                continue;
            }
            let html = Self::html(environment, report, &[*id]).await?;
            let parts = ReportHtmlParts::split(&html);
            let document = PdfDocument {
                body: parts.page(&parts.article),
                header: parts.header.as_deref().map(|header| parts.page(header)),
                footer: parts.footer.as_deref().map(|footer| parts.page(footer)),
                paper,
            };
            let content = engine.render(&document).await?;
            if let Some(name) = attachment.as_deref() {
                ReportAttachments::save(environment, &report.model, *id, name, &content).await?;
            }
            documents.push(content);
        }
        Ok(PdfMerger::merge(&documents)?)
    }

    /// The downloaded file's name, without extension: `print_report_name`
    /// for one record, the report's name otherwise.
    async fn filename(
        environment: &mut Environment,
        report: &ReportDefinition,
        ids: &[i64],
    ) -> Result<String, OrmError> {
        if let ([id], Some(expression)) = (ids, &report.print_report_name) {
            let scope = QwebScope::new().with(
                "object",
                QwebValue::Records(QwebRecords::new(&report.model, vec![*id])),
            );
            let value = QwebRendering::evaluate(environment, expression, scope).await?;
            if value.is_truthy() {
                return Ok(ValueDisplay::text(&value));
            }
        }
        Ok(report.name.clone())
    }

    async fn check_access(
        environment: &mut Environment,
        report: &ReportDefinition,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        if environment.enforces_access()
            && !report.group_ids.is_empty()
            && let Some(user_id) = environment.context().user_id()
        {
            let user = UserContextLoader::load(environment, user_id)
                .await
                .map_err(|error| CrisolError::Validation(error.to_string()))?;
            if !report
                .group_ids
                .iter()
                .any(|group| user.group_ids.contains(group))
            {
                return Err(OrmError::OperationDenied {
                    model: ReportAction::NAME.to_owned(),
                    operation: Self::PRINT.to_owned(),
                });
            }
        }
        environment
            .ensure_operation(&report.model, Self::PRINT, ids)
            .await
    }
}
