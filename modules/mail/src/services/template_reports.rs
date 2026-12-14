use std::sync::Arc;

use crisol_core::{CrisolError, FieldValues, Value};
use crisol_module_base::models::ReportAction;
use crisol_module_base::services::ReportRenderer;
use crisol_orm::{Attachment, AttachmentStore, Environment, OrmError};

pub struct TemplateReports;

impl TemplateReports {
    const PDF_REPORT: &'static str = "qweb-pdf";

    pub async fn attach(
        environment: &mut Environment,
        report_ids: &[i64],
        model: &str,
        res_id: i64,
    ) -> Result<Vec<i64>, OrmError> {
        if report_ids.is_empty() {
            return Ok(Vec::new());
        }
        let reports = environment
            .as_superuser(async |environment| {
                environment
                    .browse(ReportAction::NAME, report_ids.to_vec())
                    .read(environment, &["report_name", "report_type"])
                    .await
            })
            .await?;
        let store = Self::store(environment)?;
        let mut attachment_ids = Vec::with_capacity(reports.len());
        for report in reports {
            let reference = report
                .get("report_name")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned();
            let converter =
                if report.get("report_type").and_then(Value::as_text) == Some(Self::PDF_REPORT) {
                    ReportRenderer::PDF
                } else {
                    ReportRenderer::HTML
                };
            let output =
                ReportRenderer::render(environment, &reference, &[res_id], converter).await?;
            let checksum = store.store(&output.content).await?;
            let values = FieldValues::new()
                .with("name", output.filename.as_str())
                .with("res_model", model)
                .with("res_id", res_id)
                .with("checksum", checksum)
                .with(
                    "file_size",
                    i64::try_from(output.content.len()).unwrap_or(i64::MAX),
                )
                .with("mimetype", output.mimetype.as_str());
            let created = environment
                .as_superuser(async |environment| {
                    environment.create(Attachment::NAME, vec![values]).await
                })
                .await?;
            attachment_ids.push(created.ids()[0]);
        }
        Ok(attachment_ids)
    }

    fn store(environment: &Environment) -> Result<Arc<dyn AttachmentStore>, OrmError> {
        environment
            .services()
            .attachment_store
            .clone()
            .ok_or_else(|| {
                CrisolError::Internal("no attachment store is configured".to_owned()).into()
            })
    }
}
