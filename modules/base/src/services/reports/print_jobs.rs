use crisol_core::{Domain, FieldValues, Value};
use crisol_jobs::Job;
use crisol_orm::{Attachment, Environment, OrmError, SearchOptions};
use serde_json::json;

pub struct PrintJobs;

impl PrintJobs {
    pub async fn of_user(
        environment: &mut Environment,
        job_id: i64,
        user_id: i64,
    ) -> Result<Option<(FieldValues, Option<FieldValues>)>, OrmError> {
        let found = environment
            .as_superuser(async |environment| Self::read(environment, job_id).await)
            .await?;
        Ok(
            found
                .filter(|(job, _)| job.get("user_id").and_then(Value::as_integer) == Some(user_id)),
        )
    }

    async fn read(
        environment: &mut Environment,
        job_id: i64,
    ) -> Result<Option<(FieldValues, Option<FieldValues>)>, OrmError> {
        let Ok(jobs) = environment
            .browse(Job::NAME, vec![job_id])
            .read(environment, &["state", "error", "user_id", "handler"])
            .await
        else {
            return Ok(None);
        };
        let Some(job) = jobs.into_iter().next() else {
            return Ok(None);
        };
        let domain = Domain::equal("res_model", json!(Job::NAME))
            .and(Domain::equal("res_id", json!(job_id)));
        let file = environment
            .search_read(
                Attachment::NAME,
                &domain,
                &["name", "mimetype", "checksum"],
                &SearchOptions::new().limit(1),
            )
            .await?
            .into_iter()
            .next();
        Ok(Some((job, file)))
    }
}
