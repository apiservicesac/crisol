use crisol_core::{BoxFuture, CrisolError, FieldValues};
use crisol_hooks::{JobHandler, JobRun};
use crisol_jobs::{Job, JobQueue, NewJob};
use crisol_orm::{Attachment, Environment, OrmError};
use serde_json::json;

use crate::services::ReportRenderer;

pub struct ReportBatch;

impl ReportBatch {
    pub const NAME: &'static str = "base.report_render_batch";
    pub const THRESHOLD: usize = 20;

    pub fn is_batch(converter: &str, ids: &[i64]) -> bool {
        converter == ReportRenderer::PDF && ids.len() > Self::THRESHOLD
    }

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
        let store = environment
            .services()
            .attachment_store
            .clone()
            .ok_or_else(|| CrisolError::Internal("no attachment store is configured".to_owned()))?;
        let checksum = store.store(&output.content).await?;
        let created = environment
            .as_superuser(async |environment| {
                environment
                    .create(
                        Attachment::NAME,
                        vec![
                            FieldValues::new()
                                .with("name", output.filename.as_str())
                                .with("res_model", Job::NAME)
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
    fn name(&self) -> &str {
        Self::NAME
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::print(environment, job))
    }
}
