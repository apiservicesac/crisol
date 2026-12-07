use crisol_core::{BoxFuture, CrisolError, FieldValues};
use crisol_jobs::{JobQueue, NewJob};
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};
use serde_json::json;

use crate::services::{ReportAttachments, ReportRenderer};

/// `base.report_render_batch`: prints many records at once outside the
/// request, as the user who asked; the file becomes an attachment of the
/// job, which the user downloads when it is done.
pub struct ReportBatch;

impl ReportBatch {
    pub const NAME: &'static str = "base.report_render_batch";
    pub const JOB_MODEL: &'static str = "crisol.job";
    /// More PDF records than this print through a job.
    pub const THRESHOLD: usize = 20;

    pub fn is_batch(converter: &str, ids: &[i64]) -> bool {
        converter == ReportRenderer::PDF && ids.len() > Self::THRESHOLD
    }

    /// Queues the printing; answers the job.
    pub async fn queue(
        environment: &mut Environment,
        report: &str,
        converter: &str,
        ids: &[i64],
    ) -> Result<i64, OrmError> {
        let job = NewJob::new(Self::NAME)
            .named(&format!("Print {report} ({} records)", ids.len()))
            .arguments(json!({"report": report, "converter": converter, "ids": ids}))
            .max_attempts(1);
        Ok(JobQueue::enqueue(environment, job).await?)
    }

    async fn print(environment: &mut Environment, job: &JobRun) -> Result<(), OrmError> {
        let report = job.arguments["report"].as_str().unwrap_or_default();
        let converter = job.arguments["converter"].as_str().unwrap_or_default();
        let ids: Vec<i64> = job.arguments["ids"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_i64)
            .collect();
        let output = ReportRenderer::render(environment, report, &ids, converter).await?;
        let store = environment.attachment_store().cloned().ok_or_else(|| {
            CrisolError::Validation("No attachment store is configured.".to_owned())
        })?;
        let checksum = store.store(&output.content).await?;
        let created = environment
            .as_superuser(async |environment| {
                environment
                    .create(
                        ReportAttachments::ATTACHMENT_MODEL,
                        vec![
                            FieldValues::new()
                                .with("name", output.filename.as_str())
                                .with("res_model", Self::JOB_MODEL)
                                .with("res_id", job.job_id)
                                .with("checksum", checksum)
                                .with("file_size", output.content.len() as i64)
                                .with("mimetype", output.mimetype.as_str()),
                        ],
                    )
                    .await
            })
            .await;
        created.map(|_| ())
    }
}

impl JobHandler for ReportBatch {
    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::print(environment, job))
    }
}
