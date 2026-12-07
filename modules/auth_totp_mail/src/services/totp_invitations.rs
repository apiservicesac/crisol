use crisol_core::{CodeTerm, Value};
use crisol_module_base::services::{ConfigParameters, XmlReferences};
use crisol_module_mail::services::{MailQueue, TemplateMailer};
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

/// Invite to use 2FA (Odoo's `action_totp_invite`): emails the users
/// without a second factor the invitation, at once.
pub struct TotpInvitations;

impl TotpInvitations {
    pub const USER_MODEL: &'static str = "res.users";
    pub const TEMPLATE: &'static str = "auth_totp_mail.mail_template_totp_invite";
    pub const BASE_URL_PARAMETER: &'static str = "web.base.url";
    pub const DEFAULT_BASE_URL: &'static str = "http://localhost:8090";
    /// Where the invitation leads: the web client, whose My Preferences ▸
    /// Security has Enable 2FA.
    pub const PAGE: &'static str = "/crisol";
    pub const SENT: CodeTerm = CodeTerm::new(
        "auth_totp_mail",
        "Invitation to use two-factor authentication sent for the following user(s): %s",
        file!(),
    );

    pub async fn invite(environment: &mut Environment, user_ids: &[i64]) -> Result<Json, OrmError> {
        let base = ConfigParameters::get_str(environment, Self::BASE_URL_PARAMETER)
            .await?
            .unwrap_or_else(|| Self::DEFAULT_BASE_URL.to_owned());
        let inviter = match environment.user_id() {
            Some(user_id) => environment
                .display_names(Self::USER_MODEL, &[user_id])
                .await?
                .remove(&user_id)
                .unwrap_or_default(),
            None => String::new(),
        };
        let context = json!({
            "invite_url": format!("{}{}", base.trim_end_matches('/'), Self::PAGE),
            "inviter": inviter,
        });
        let template_id = XmlReferences::record_id(environment, Self::TEMPLATE).await?;
        let invited = environment
            .as_superuser(async |environment| {
                let users = environment
                    .browse(Self::USER_MODEL, user_ids.to_vec())
                    .read(environment, &["id", "name", "totp_enabled"])
                    .await?;
                let mut names = Vec::new();
                for user in users {
                    if user.get("totp_enabled") == Some(&Value::Boolean(true)) {
                        continue;
                    }
                    let Some(user_id) = user.get("id").and_then(Value::as_integer) else {
                        continue;
                    };
                    let mail_id =
                        TemplateMailer::send_mail(environment, template_id, user_id, &context)
                            .await?;
                    MailQueue::send(environment, &[mail_id]).await?;
                    names.push(
                        user.get("name")
                            .and_then(Value::as_text)
                            .unwrap_or_default()
                            .to_owned(),
                    );
                }
                Ok::<_, OrmError>(names)
            })
            .await;
        let names = invited?;
        Ok(json!({
            "type": "ir.actions.client",
            "tag": "display_notification",
            "params": {
                "type": "info",
                "sticky": false,
                "message": environment.translate(&Self::SENT).replace("%s", &names.join(", ")),
            },
        }))
    }
}
