use crisol_core::{CodeTerm, FieldValues, Value};
use crisol_module_base::models::ServerAction;
use crisol_orm::{Environment, OrmError};

use crate::MailModule;
use crate::models::MailTemplate;

pub struct TemplateContextualAction;

impl TemplateContextualAction {
    pub const NO_MODEL: CodeTerm = CodeTerm::new(
        MailModule::NAME,
        "Choose the model the template applies to first.",
        file!(),
    );
    const SEND_EMAIL: &'static str = "mail_post";

    pub async fn create(environment: &mut Environment, template_id: i64) -> Result<(), OrmError> {
        let rows = environment
            .browse(MailTemplate::NAME, vec![template_id])
            .read(environment, &["name", "model_id", "contextual_action_id"])
            .await?;
        let Some(template) = rows.first() else {
            return Ok(());
        };
        if template
            .get("contextual_action_id")
            .and_then(Value::as_integer)
            .is_some()
        {
            return Ok(());
        }
        let Some(model_id) = template.get("model_id").and_then(Value::as_integer) else {
            return Err(environment.user_error(Self::NO_MODEL));
        };
        let name = template
            .get("name")
            .and_then(Value::as_text)
            .unwrap_or_default();
        let action = environment
            .create(
                ServerAction::NAME,
                vec![
                    FieldValues::new()
                        .with("name", format!("Send Mail ({name})"))
                        .with("model_id", model_id)
                        .with("binding_model_id", model_id)
                        .with("state", Self::SEND_EMAIL)
                        .with("template_id", template_id)
                        .with("mail_post_method", "email"),
                ],
            )
            .await?
            .ids()[0];
        environment
            .browse(MailTemplate::NAME, vec![template_id])
            .write(
                environment,
                FieldValues::new().with("contextual_action_id", action),
            )
            .await
    }

    pub async fn remove(environment: &mut Environment, template_id: i64) -> Result<(), OrmError> {
        let rows = environment
            .browse(MailTemplate::NAME, vec![template_id])
            .read(environment, &["contextual_action_id"])
            .await?;
        let Some(action) = rows
            .first()
            .and_then(|row| row.get("contextual_action_id"))
            .and_then(Value::as_integer)
        else {
            return Ok(());
        };
        environment
            .browse(ServerAction::NAME, vec![action])
            .unlink(environment)
            .await
    }
}
