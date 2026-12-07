use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::services::MailServerSettings;
use crisol_core::{CodeTerm, CrisolError};
use crisol_transport::SmtpDelivery;

/// `ir.mail_server`: an SMTP server outgoing emails go through (Odoo's,
/// without certificate and command line authentication). The one with the
/// lowest `sequence` sends the mails that name none.
#[model(
    name = "ir.mail_server",
    description = "Mail Server",
    order = "sequence, id"
)]
pub struct MailServer {
    pub id: i64,
    #[field(string = "Name", required, index)]
    pub name: String,
    #[field(
        string = "FROM Filtering",
        help = "Comma-separated list of addresses or domains for which this server can be used.\ne.g.: \"notification@odoo.com\" or \"odoo.com\""
    )]
    pub from_filter: Option<String>,
    #[field(string = "SMTP Server", help = "Hostname or IP of SMTP server")]
    pub smtp_host: Option<String>,
    #[field(
        string = "SMTP Port",
        help = "SMTP Port. Usually 465 for SSL, and 25 or 587 for other cases.",
        default = 25
    )]
    pub smtp_port: i64,
    #[field(
        string = "Authenticate with",
        selection = [("login", "Username")],
        default = "login",
        required
    )]
    pub smtp_authentication: String,
    #[field(
        string = "Username",
        help = "Optional username for SMTP authentication"
    )]
    pub smtp_user: Option<String>,
    #[field(
        string = "Password",
        help = "Optional password for SMTP authentication",
        secret
    )]
    pub smtp_pass: Option<String>,
    #[field(
        string = "Connection Encryption",
        selection = [
            ("none", "None"),
            ("starttls_strict", "TLS (STARTTLS), encryption and validation"),
            ("starttls", "TLS (STARTTLS), encryption only"),
            ("ssl_strict", "SSL/TLS, encryption and validation"),
            ("ssl", "SSL/TLS, encryption only")
        ],
        default = "starttls_strict",
        required,
        help = "Choose the connection encryption scheme:\n- None: SMTP sessions are done in cleartext.\n- TLS (STARTTLS): TLS encryption is requested at start of SMTP session (Recommended)\n- SSL/TLS: SMTP sessions are encrypted with SSL/TLS through a dedicated port (default: 465)\n\nChoose an additionnal variant for SSL or TLS:\n- encryption and validation: encrypt the data and authentify the server using its SSL certificate (Recommended)\n- encryption only: encrypt the data but skip server authentication"
    )]
    pub smtp_encryption: String,
    #[field(
        string = "Priority",
        help = "When no specific mail server is requested for a mail, the highest priority one is used. Default priority is 10 (smaller number = higher priority)",
        default = 10
    )]
    pub sequence: i64,
    #[field(default = true)]
    pub active: bool,
}

impl MailServer {
    pub const SUCCESSFUL_TEST: CodeTerm = CodeTerm::new(
        "base",
        "Connection Test Successful!",
        "modules/base/src/models/mail_server.rs",
    );
}

#[methods]
impl MailServer {
    /// Test Connection: connects, greets and authenticates without sending
    /// anything, and answers Odoo's success notification.
    #[api(write)]
    async fn test_smtp_connection(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        for server_id in records.ids() {
            let settings = MailServerSettings::read(environment, *server_id).await?;
            SmtpDelivery::test_connection(&settings)
                .await
                .map_err(|failure| CrisolError::Validation(failure.reason))?;
        }
        Ok(json!({
            "type": "ir.actions.client",
            "tag": "display_notification",
            "params": {
                "message": environment.translate(&Self::SUCCESSFUL_TEST),
                "type": "success",
                "sticky": false
            }
        }))
    }
}
