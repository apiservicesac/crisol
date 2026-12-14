use chrono::{Duration, Utc};
use crisol_core::{BoxFuture, Domain};
use crisol_hooks::{JobHandler, JobRun};
use crisol_orm::{Environment, OrmError, SearchOptions};

use crate::models::Bus;

pub struct BusCleanup;

impl BusCleanup {
    pub const NAME: &'static str = "bus.cleanup";
    pub const KEPT_FOR_HOURS: i64 = 1;
}

impl JobHandler for BusCleanup {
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
                    let old = environment
                        .search(
                            Bus::NAME,
                            &Domain::until(
                                "create_date",
                                Utc::now() - Duration::hours(Self::KEPT_FOR_HOURS),
                            ),
                            &SearchOptions::new(),
                        )
                        .await?;
                    old.unlink(environment).await
                })
                .await
        })
    }
}
