use crisol_core::Value;
use crisol_orm::{Environment, OrmError};

/// The frame of notification emails (Odoo's `mail_notification_layout`,
/// reduced): the record's name above the message, the company below.
pub struct EmailLayout;

impl EmailLayout {
    pub const COMPANY_MODEL: &'static str = "res.company";

    pub async fn notification(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        body: &str,
    ) -> Result<String, OrmError> {
        let record_name = environment
            .display_names(model, &[res_id])
            .await?
            .remove(&res_id)
            .unwrap_or_default();
        let company = Self::company_name(environment).await?;
        Ok(format!(
            "<div style=\"font-family: sans-serif; font-size: 14px; color: #1f2937;\">\
             <p style=\"font-size: 18px; font-weight: bold; margin: 0 0 12px;\">{}</p>\
             <div>{body}</div>\
             <hr style=\"border: none; border-top: 1px solid #e5e7eb; margin: 16px 0;\"/>\
             <p style=\"color: #6b7280; font-size: 12px;\">Sent by {} using Crisol</p>\
             </div>",
            Self::escape(&record_name),
            Self::escape(&company)
        ))
    }

    /// Text made safe inside HTML.
    pub fn escape(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#39;")
    }

    async fn company_name(environment: &mut Environment) -> Result<String, OrmError> {
        let Some(company_id) = environment.company_id() else {
            return Ok(String::new());
        };
        let rows = environment
            .browse(Self::COMPANY_MODEL, vec![company_id])
            .read(environment, &["name"])
            .await?;
        Ok(rows
            .first()
            .and_then(|row| row.get("name"))
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned())
    }
}
