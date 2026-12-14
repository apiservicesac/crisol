use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_loader::ReflectedModel;
use crisol_macros::{methods, model};
use crisol_module_base::services::{ActionResponse, DisplayNotification, NotificationKind};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::FetchmailServers;

#[model(
    name = "fetchmail.server",
    description = "Incoming Mail Server",
    order = "priority, id"
)]
pub struct FetchmailServer {
    pub id: i64,
    #[field(string = "Name", required)]
    pub name: String,
    #[field(string = "Active", default = true)]
    pub active: bool,
    #[field(
        string = "Status",
        selection = [("draft", "Not Confirmed"), ("done", "Confirmed")],
        default = "draft",
        required,
        readonly
    )]
    pub state: String,
    #[field(
        string = "Server Name",
        help = "Hostname or IP of the mail server",
        required
    )]
    pub server: String,
    #[field(string = "Port", default = 993, required)]
    pub port: i64,
    #[field(
        string = "Server Type",
        selection = [("imap", "IMAP Server")],
        default = "imap",
        required
    )]
    pub server_type: String,
    #[field(
        string = "SSL/TLS",
        help = "Connections are encrypted with SSL/TLS through a dedicated port (default: IMAPS=993)",
        default = true
    )]
    pub is_ssl: bool,
    #[field(string = "Username", required)]
    pub user: String,
    #[field(string = "Password", secret)]
    pub password: Option<String>,
    #[field(
        string = "Create a New Record",
        help = "Process each incoming mail as part of a conversation corresponding to this document type. This will create new documents for new conversations, or attach follow-up emails to the existing conversations (documents).",
        on_delete = "set_null"
    )]
    pub object_id: Option<Many2one<ReflectedModel>>,
    #[field(
        string = "Server Priority",
        help = "Defines the order of processing, lower values mean higher priority",
        default = 5
    )]
    pub priority: i64,
    #[field(string = "Last Fetch Date", readonly)]
    pub date: Option<DateTime<Utc>>,
}

#[methods]
impl FetchmailServer {
    #[api(write, description = "Test the connection and confirm the server")]
    async fn button_confirm_login(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        for id in records.ids().to_vec() {
            FetchmailServers::confirm(environment, id).await?;
        }
        Ok(ActionResponse::Notification(DisplayNotification::new(
            NotificationKind::Success,
            environment.translate(&FetchmailServers::CONNECTED),
        ))
        .into())
    }

    #[api(write, description = "Put the server back to not confirmed")]
    async fn set_draft(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        records
            .write(
                environment,
                crisol_core::FieldValues::new().with("state", "draft"),
            )
            .await?;
        Ok(ActionResponse::Reload.into())
    }

    #[api(write, description = "Fetch the server's unseen emails now")]
    async fn fetch_mail(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        for id in records.ids().to_vec() {
            FetchmailServers::fetch(environment, id).await?;
        }
        Ok(ActionResponse::Reload.into())
    }
}
