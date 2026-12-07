use crisol_core::Value;
use crisol_orm::{Environment, OrmError, PdfPaper};

use crate::models::PaperPageSize;

/// The paper of a report: its own paper format, else its company's, else A4.
pub struct ReportPaper;

impl ReportPaper {
    pub const PAPER_MODEL: &'static str = "report.paperformat";
    pub const COMPANY_MODEL: &'static str = "res.company";

    pub async fn of(
        environment: &mut Environment,
        paperformat_id: Option<i64>,
    ) -> Result<PdfPaper, OrmError> {
        environment.enter_sudo();
        let paper = Self::read(environment, paperformat_id).await;
        environment.leave_sudo();
        paper
    }

    async fn read(
        environment: &mut Environment,
        paperformat_id: Option<i64>,
    ) -> Result<PdfPaper, OrmError> {
        let paperformat_id = match paperformat_id {
            Some(id) => Some(id),
            None => match environment.company_id() {
                Some(company_id) => environment
                    .browse(Self::COMPANY_MODEL, vec![company_id])
                    .read(environment, &["paperformat_id"])
                    .await?
                    .first()
                    .and_then(|company| company.get("paperformat_id").and_then(Value::as_integer)),
                None => None,
            },
        };
        let Some(paperformat_id) = paperformat_id else {
            return Ok(PdfPaper::A4);
        };
        let rows = environment
            .browse(Self::PAPER_MODEL, vec![paperformat_id])
            .read(
                environment,
                &[
                    "format",
                    "page_width",
                    "page_height",
                    "orientation",
                    "margin_top",
                    "margin_bottom",
                    "margin_left",
                    "margin_right",
                ],
            )
            .await?;
        let Some(format) = rows.first() else {
            return Ok(PdfPaper::A4);
        };
        let (width, height) = PaperPageSize::of(format);
        if width <= 0.0 || height <= 0.0 {
            return Ok(PdfPaper::A4);
        }
        let margin = |field: &str| match format.get(field) {
            Some(Value::Float(millimetres)) => *millimetres,
            Some(Value::Integer(millimetres)) => *millimetres as f64,
            _ => 0.0,
        };
        Ok(PdfPaper {
            width,
            height,
            margin_top: margin("margin_top"),
            margin_bottom: margin("margin_bottom"),
            margin_left: margin("margin_left"),
            margin_right: margin("margin_right"),
        })
    }
}
