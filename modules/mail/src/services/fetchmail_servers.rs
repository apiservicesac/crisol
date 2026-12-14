use chrono::Utc;
use crisol_core::{CodeTerm, Domain, FieldValues, Order, Value};
use crisol_loader::ReflectedModel;
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_transport::{ImapInbox, ImapSettings};
use serde_json::json;

use super::MailGateway;
use crate::MailModule;
use crate::models::FetchmailServer;

pub struct FetchmailServers;

impl FetchmailServers {
    pub const BATCH_SIZE: usize = 50;
    pub const CONNECTED: CodeTerm =
        CodeTerm::new(MailModule::NAME, "Connection Test Successful!", file!());
    pub const FAILED: CodeTerm = CodeTerm::new(
        MailModule::NAME,
        "Connection Test Failed! Here is what we got instead:\n %s",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 2] = [Self::CONNECTED, Self::FAILED];
    const CONFIRMED: &'static str = "done";

    pub async fn confirm(environment: &mut Environment, server_id: i64) -> Result<(), OrmError> {
        let (settings, _) = Self::settings(environment, server_id).await?;
        if let Err(failure) = ImapInbox::test_connection(&settings).await {
            let message = environment
                .translate(&Self::FAILED)
                .replace("%s", &failure.reason);
            return Err(crisol_core::CrisolError::UserError(message).into());
        }
        environment
            .browse(FetchmailServer::NAME, vec![server_id])
            .write(
                environment,
                FieldValues::new().with("state", Self::CONFIRMED),
            )
            .await
    }

    pub async fn fetch(environment: &mut Environment, server_id: i64) -> Result<usize, OrmError> {
        let (settings, default_model) = Self::settings(environment, server_id).await?;
        let messages = ImapInbox::unseen(&settings, Self::BATCH_SIZE)
            .await
            .map_err(|failure| crisol_core::CrisolError::UserError(failure.reason))?;
        for raw in &messages {
            MailGateway::process(environment, raw, default_model.as_deref()).await?;
        }
        environment
            .as_superuser(async |environment| {
                environment
                    .browse(FetchmailServer::NAME, vec![server_id])
                    .write(
                        environment,
                        FieldValues::new().with("date", Value::DateTime(Utc::now())),
                    )
                    .await
            })
            .await?;
        Ok(messages.len())
    }

    pub async fn fetch_confirmed(environment: &mut Environment) -> Result<usize, OrmError> {
        let servers = environment
            .as_superuser(async |environment| {
                environment
                    .search(
                        FetchmailServer::NAME,
                        &Domain::equal("state", json!(Self::CONFIRMED)),
                        &SearchOptions::new().order(Order::by("priority").then_by("id")),
                    )
                    .await
            })
            .await?;
        let mut fetched = 0;
        for server_id in servers.ids().to_vec() {
            fetched += Self::fetch(environment, server_id).await?;
        }
        Ok(fetched)
    }

    async fn settings(
        environment: &mut Environment,
        server_id: i64,
    ) -> Result<(ImapSettings, Option<String>), OrmError> {
        environment
            .as_superuser(async |environment| {
                let rows = environment
                    .browse(FetchmailServer::NAME, vec![server_id])
                    .read(
                        environment,
                        &["server", "port", "is_ssl", "user", "password", "object_id"],
                    )
                    .await?;
                let row = rows.first().cloned().unwrap_or_default();
                let text = |name: &str| {
                    row.get(name)
                        .and_then(Value::as_text)
                        .unwrap_or_default()
                        .to_owned()
                };
                let default_model = match row.get("object_id").and_then(Value::as_integer) {
                    Some(model_id) => environment
                        .browse(ReflectedModel::NAME, vec![model_id])
                        .read(environment, &["model"])
                        .await?
                        .first()
                        .and_then(|model| model.get("model"))
                        .and_then(Value::as_text)
                        .map(str::to_owned),
                    None => None,
                };
                Ok((
                    ImapSettings {
                        host: text("server"),
                        port: u16::try_from(
                            row.get("port").and_then(Value::as_integer).unwrap_or(993),
                        )
                        .unwrap_or(993),
                        user: text("user"),
                        password: text("password"),
                        ssl: row.get("is_ssl") == Some(&Value::Boolean(true)),
                    },
                    default_model,
                ))
            })
            .await
    }
}
