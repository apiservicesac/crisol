use crisol_orm::{Environment, OrmError};

use super::{PrintedReport, ReportRenderer};
use crate::jobs::ReportBatch;

pub struct ReportPrinting;

impl ReportPrinting {
    pub async fn print(
        environment: &mut Environment,
        report: &str,
        converter: &str,
        ids: &[i64],
    ) -> Result<PrintedReport, OrmError> {
        if ReportBatch::is_batch(converter, ids) {
            let job_id = ReportBatch::queue(environment, report, converter, ids).await?;
            return Ok(PrintedReport::Queued { job_id });
        }
        let output = ReportRenderer::render(environment, report, ids, converter).await?;
        Ok(PrintedReport::File(output))
    }
}
