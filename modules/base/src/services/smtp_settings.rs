use crisol_core::{CrisolError, FieldValues, Value};
use crisol_orm::{Environment, OrmError};

/// How to reach one `ir.mail_server`, read as the superuser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmtpSettings {
    pub host: String,
    pub port: u16,
    pub user: Option<String>,
    pub password: Option<String>,
    /// One of Odoo's `smtp_encryption` values.
    pub encryption: String,
}

impl SmtpSettings {
    pub const MODEL: &'static str = "ir.mail_server";
    pub const FIELDS: [&'static str; 5] = [
        "smtp_host",
        "smtp_port",
        "smtp_user",
        "smtp_pass",
        "smtp_encryption",
    ];
    pub const NO_ENCRYPTION: &'static str = "none";
    pub const STARTTLS: &'static str = "starttls";
    pub const STARTTLS_STRICT: &'static str = "starttls_strict";
    pub const SSL: &'static str = "ssl";
    pub const SSL_STRICT: &'static str = "ssl_strict";

    pub async fn of_server(
        environment: &mut Environment,
        server_id: i64,
    ) -> Result<Self, OrmError> {
        environment.enter_sudo();
        let rows = environment
            .browse(Self::MODEL, vec![server_id])
            .read(environment, &Self::FIELDS)
            .await;
        environment.leave_sudo();
        let row = rows?
            .into_iter()
            .next()
            .ok_or_else(|| CrisolError::Validation(format!("mail server {server_id} not found")))?;
        Self::from_values(&row)
    }

    fn from_values(row: &FieldValues) -> Result<Self, OrmError> {
        let text = |name: &str| {
            row.get(name)
                .and_then(Value::as_text)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        };
        let host = text("smtp_host")
            .ok_or_else(|| CrisolError::Validation("The SMTP server has no host.".to_owned()))?;
        let port = row
            .get("smtp_port")
            .and_then(Value::as_integer)
            .and_then(|port| u16::try_from(port).ok())
            .ok_or_else(|| CrisolError::Validation("The SMTP port is not valid.".to_owned()))?;
        Ok(Self {
            host,
            port,
            user: text("smtp_user"),
            password: text("smtp_pass"),
            encryption: text("smtp_encryption").unwrap_or_else(|| Self::STARTTLS_STRICT.to_owned()),
        })
    }

    /// Whether the server's certificate is checked (the `_strict` variants).
    pub fn validates_certificate(&self) -> bool {
        matches!(
            self.encryption.as_str(),
            Self::STARTTLS_STRICT | Self::SSL_STRICT
        )
    }
}
