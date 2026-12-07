use crisol_core::{CodeTerm, CrisolError, Value};
use crisol_module_base::services::XmlReferences;
use crisol_module_mail::services::{MailQueue, TemplateMailer};
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

use super::{SignupTokens, SignupUrl};

/// Emails users their signup link (Odoo's `_action_reset_password`): an
/// invitation (`auth_signup.set_password_email`) for users who never
/// logged in, a password reset (`auth_signup.reset_password_email`) for
/// the others, sent at once through the mail queue.
pub struct SignupInvitations;

impl SignupInvitations {
    pub const USER_MODEL: &'static str = "res.users";
    pub const INVITATION_TEMPLATE: &'static str = "auth_signup.set_password_email";
    pub const RESET_TEMPLATE: &'static str = "auth_signup.reset_password_email";
    pub const RESET_SENT: CodeTerm = CodeTerm::new(
        "auth_signup",
        "A reset password link was sent by email",
        "modules/auth_signup/src/services/signup_invitations.rs",
    );
    pub const SIGNUP_SENT: CodeTerm = CodeTerm::new(
        "auth_signup",
        "A signup link was sent by email",
        "modules/auth_signup/src/services/signup_invitations.rs",
    );
    pub const NO_EMAIL: CodeTerm = CodeTerm::new(
        "auth_signup",
        "Cannot send email: user %s has no email address.",
        "modules/auth_signup/src/services/signup_invitations.rs",
    );
    pub const ARCHIVED: CodeTerm = CodeTerm::new(
        "auth_signup",
        "You cannot perform this action on an archived user.",
        "modules/auth_signup/src/services/signup_invitations.rs",
    );
    pub const DELIVERY_FAILED: CodeTerm = CodeTerm::new(
        "auth_signup",
        "There was an error when trying to deliver your Email, please check your configuration: %s",
        "modules/auth_signup/src/services/signup_invitations.rs",
    );
    pub const MESSAGES: [CodeTerm; 5] = [
        Self::RESET_SENT,
        Self::SIGNUP_SENT,
        Self::NO_EMAIL,
        Self::ARCHIVED,
        Self::DELIVERY_FAILED,
    ];

    /// Sends each user their link; answers Odoo's notification.
    pub async fn send(environment: &mut Environment, user_ids: &[i64]) -> Result<Json, OrmError> {
        let users = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::USER_MODEL, user_ids.to_vec())
                    .read(
                        environment,
                        &["id", "name", "email", "partner_id", "login_date", "active"],
                    )
                    .await
            })
            .await;
        let mut message = Self::SIGNUP_SENT;
        for user in users? {
            let name = user
                .get("name")
                .and_then(Value::as_text)
                .unwrap_or_default();
            if user.get("active") == Some(&Value::Boolean(false)) {
                return Err(CrisolError::Validation(Self::ARCHIVED.source.to_owned()).into());
            }
            if user
                .get("email")
                .and_then(Value::as_text)
                .is_none_or(|email| email.trim().is_empty())
            {
                return Err(
                    CrisolError::Validation(Self::NO_EMAIL.source.replace("%s", name)).into(),
                );
            }
            let (Some(user_id), Some(partner_id)) = (
                user.get("id").and_then(Value::as_integer),
                user.get("partner_id").and_then(Value::as_integer),
            ) else {
                continue;
            };
            let has_logged_in = !user.get("login_date").is_none_or(Value::is_null);
            let (signup_type, template) = if has_logged_in {
                message = Self::RESET_SENT;
                (SignupTokens::RESET, Self::RESET_TEMPLATE)
            } else {
                (SignupTokens::SIGNUP, Self::INVITATION_TEMPLATE)
            };
            let token = SignupTokens::prepare(environment, partner_id, signup_type).await?;
            let url = SignupUrl::of(environment, &token).await?;
            let template_id = XmlReferences::record_id(environment, template).await?;
            let mail_id = TemplateMailer::send_mail(
                environment,
                template_id,
                user_id,
                &json!({"signup_url": url}),
            )
            .await?;
            MailQueue::send(environment, &[mail_id]).await?;
            if let Some(reason) = MailQueue::failure(environment, mail_id).await? {
                return Err(CrisolError::Validation(
                    Self::DELIVERY_FAILED.source.replace("%s", &reason),
                )
                .into());
            }
        }
        Ok(json!({
            "type": "ir.actions.client",
            "tag": "display_notification",
            "params": {"message": environment.translate(&message), "type": "success", "sticky": false}
        }))
    }
}
