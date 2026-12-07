use crisol_core::{CrisolError, FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use crisol_transport::SmtpSettings;

/// Reads how to reach an `ir.mail_server` (as the superuser) into the
/// `SmtpSettings` that `SmtpDelivery` connects with.
pub struct MailServerSettings;

impl MailServerSettings {
    pub const MODEL: &'static str = "ir.mail_server";
    pub const FIELDS: [&'static str; 5] = [
        "smtp_host",
        "smtp_port",
        "smtp_user",
        "smtp_pass",
        "smtp_encryption",
    ];

    pub async fn read(
        environment: &mut Environment,
        server_id: i64,
    ) -> Result<SmtpSettings, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::MODEL, vec![server_id])
                    .read(environment, &Self::FIELDS)
                    .await
            })
            .await;
        let row = rows?
            .into_iter()
            .next()
            .ok_or_else(|| CrisolError::Validation(format!("mail server {server_id} not found")))?;
        Self::from_values(&row)
    }

    fn from_values(row: &FieldValues) -> Result<SmtpSettings, OrmError> {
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
        Ok(SmtpSettings {
            host,
            port,
            user: text("smtp_user"),
            password: text("smtp_pass"),
            encryption: text("smtp_encryption")
                .unwrap_or_else(|| SmtpSettings::STARTTLS_STRICT.to_owned()),
        })
    }
}
