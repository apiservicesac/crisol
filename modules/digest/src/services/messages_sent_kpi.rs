use chrono::{DateTime, Utc};
use crisol_core::{BoxFuture, CodeTerm, Domain};
use crisol_module_mail::models::Message;
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use super::DigestKpi;
use crate::DigestModule;

pub struct MessagesSentKpi;

impl MessagesSentKpi {
    pub const LABEL: CodeTerm = CodeTerm::new(DigestModule::NAME, "Messages Sent", file!());
    pub const COUNTED_TYPES: [&'static str; 2] = ["comment", "email"];
}

impl DigestKpi for MessagesSentKpi {
    fn field(&self) -> &'static str {
        "kpi_mail_message_total"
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
        let _ = company;
        Box::pin(async move {
            let count = environment
                .as_superuser(async |environment| {
                    environment
                        .search_count(
                            Message::NAME,
                            &Domain::is_in("message_type", json!(Self::COUNTED_TYPES))
                                .and(Domain::since("create_date", start))
                                .and(Domain::until("create_date", end)),
                            &SearchOptions::new(),
                        )
                        .await
                })
                .await?;
            Ok(count as f64)
        })
    }
}
