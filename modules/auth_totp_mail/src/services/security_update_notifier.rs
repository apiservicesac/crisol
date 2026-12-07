use chrono::Utc;
use crisol_core::{BoxFuture, CodeTerm, FieldValues, Value};
use crisol_module_base::services::XmlReferences;
use crisol_module_mail::services::TemplateMailer;
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};
use serde_json::json;

/// Tells users by email that their second factor was turned on or off
/// (Odoo's `res.users.write` in `auth_totp_mail` and
/// `_notify_security_setting_update`), through the queue.
pub struct SecurityUpdateNotifier;

impl SecurityUpdateNotifier {
    pub const MODEL: &'static str = "res.users";
    pub const SECRET_FIELD: &'static str = "totp_secret";
    pub const TEMPLATE: &'static str = "auth_totp_mail.account_security_alert";
    pub const ACTIVATED_SUBJECT: CodeTerm =
        CodeTerm::new("auth_totp_mail", "Security Update: 2FA Activated", file!());
    pub const ACTIVATED: CodeTerm = CodeTerm::new(
        "auth_totp_mail",
        "Two-factor authentication has been activated on your account",
        file!(),
    );
    pub const DEACTIVATED_SUBJECT: CodeTerm = CodeTerm::new(
        "auth_totp_mail",
        "Security Update: 2FA Deactivated",
        file!(),
    );
    pub const DEACTIVATED: CodeTerm = CodeTerm::new(
        "auth_totp_mail",
        "Two-factor authentication has been deactivated on your account",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 4] = [
        Self::ACTIVATED_SUBJECT,
        Self::ACTIVATED,
        Self::DEACTIVATED_SUBJECT,
        Self::DEACTIVATED,
    ];

    async fn notify(
        environment: &mut Environment,
        user_ids: &[i64],
        activated: bool,
    ) -> Result<(), OrmError> {
        let Ok(template_id) = XmlReferences::record_id(environment, Self::TEMPLATE).await else {
            return Ok(());
        };
        let (subject, content) = if activated {
            (Self::ACTIVATED_SUBJECT, Self::ACTIVATED)
        } else {
            (Self::DEACTIVATED_SUBJECT, Self::DEACTIVATED)
        };
        let context = json!({
            "subject": environment.translate(&subject),
            "content": environment.translate(&content),
            "date": Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string(),
        });

        environment
            .as_superuser(async |environment| {
                let users = environment
                    .browse(Self::MODEL, user_ids.to_vec())
                    .read(environment, &["id", "email"])
                    .await?;
                for user in users {
                    let has_email = user
                        .get("email")
                        .and_then(Value::as_text)
                        .is_some_and(|email| !email.trim().is_empty());
                    if let (true, Some(user_id)) =
                        (has_email, user.get("id").and_then(Value::as_integer))
                    {
                        TemplateMailer::send_mail(environment, template_id, user_id, &context)
                            .await?;
                    }
                }
                Ok(())
            })
            .await
    }
}

impl RecordObserver for SecurityUpdateNotifier {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name == Self::MODEL
    }

    fn previous_fields(&self, schema: &ModelSchema) -> Vec<String> {
        let _ = schema;
        Vec::new()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = (environment, model, ids);
        Box::pin(async { Ok(()) })
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = model;
        Box::pin(async move {
            let Some(secret) = values.get(Self::SECRET_FIELD) else {
                return Ok(());
            };
            let activated = secret.as_text().is_some_and(|secret| !secret.is_empty());
            let ids: Vec<i64> = previous
                .iter()
                .filter_map(|record| record.get("id").and_then(Value::as_integer))
                .collect();
            Self::notify(environment, &ids, activated).await
        })
    }

    fn unlinking<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = (environment, model, ids);
        Box::pin(async { Ok(()) })
    }
}
