use chrono::{DateTime, Utc};
use crisol_core::{BoxFuture, CodeTerm, Domain};
use crisol_module_base::models::User;
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use super::DigestKpi;
use crate::DigestModule;

pub struct UsersConnectedKpi;

impl UsersConnectedKpi {
    pub const LABEL: CodeTerm = CodeTerm::new(DigestModule::NAME, "Connected Users", file!());
}

impl DigestKpi for UsersConnectedKpi {
    fn field(&self) -> &'static str {
        "kpi_res_users_connected"
    }

    fn label(&self) -> CodeTerm {
        Self::LABEL
    }

    fn value<'a>(
        &'a self,
        environment: &'a mut Environment,
        company: i64,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> BoxFuture<'a, Result<f64, OrmError>> {
        Box::pin(async move {
            let count = environment
                .as_superuser(async |environment| {
                    environment
                        .search_count(
                            User::NAME,
                            &Domain::equal("company_id", json!(company))
                                .and(Domain::since("login_date", start))
                                .and(Domain::until("login_date", end)),
                            &SearchOptions::new(),
                        )
                        .await
                })
                .await?;
            Ok(count as f64)
        })
    }
}
