use chrono::Utc;
use crisol_core::{BoxFuture, Domain, DomainOperator, Value};
use crisol_hooks::{JobHandler, JobRun};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use crate::models::Digest;
use crate::services::{DigestSender, DigestSubscriptions};

pub struct DigestSendJob;

impl DigestSendJob {
    pub const NAME: &'static str = "digest.send_due";

    async fn due(environment: &mut Environment) -> Result<Vec<i64>, OrmError> {
        let today = Utc::now().date_naive().to_string();
        let rows = environment
            .search_read(
                Digest::NAME,
                &Domain::equal("state", json!(DigestSubscriptions::ACTIVATED)).and(
                    Domain::condition("next_run_date", DomainOperator::LessOrEqual, json!(today))
                        .or(Domain::equal("next_run_date", json!(false))),
                ),
                &["id"],
                &SearchOptions::new(),
            )
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| row.get("id").and_then(Value::as_integer))
            .collect())
    }
}

impl JobHandler for DigestSendJob {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = job;
        Box::pin(async move {
            environment
                .as_superuser(async |environment| {
                    for digest in Self::due(environment).await? {
                        DigestSender::send(environment, digest).await?;
                    }
                    Ok(())
                })
                .await
        })
    }
}
