use crisol_core::{CodeTerm, Domain, FieldValues, Value};
use crisol_loader::ReflectedModel;
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use crate::MailModule;
use crate::models::{ComposeMessage, MailTemplate};

pub struct TemplateSaving;

impl TemplateSaving {
    pub const NO_SUBJECT: CodeTerm = CodeTerm::new(
        MailModule::NAME,
        "Write a subject first: it names the new template.",
        file!(),
    );

    pub async fn save(environment: &mut Environment, wizard_id: i64) -> Result<i64, OrmError> {
        let rows = environment
            .browse(ComposeMessage::NAME, vec![wizard_id])
            .read(environment, &["model", "subject", "body"])
            .await?;
        let Some(wizard) = rows.first() else {
            return Ok(0);
        };
        let subject = wizard
            .get("subject")
            .and_then(Value::as_text)
            .map(str::trim)
            .filter(|subject| !subject.is_empty())
            .map(str::to_owned);
        let Some(subject) = subject else {
            return Err(environment.user_error(Self::NO_SUBJECT));
        };
        let model = wizard
            .get("model")
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned();
        let model_id = environment
            .as_superuser(async |environment| {
                environment
                    .search(
                        ReflectedModel::NAME,
                        &Domain::equal("model", json!(model)),
                        &SearchOptions::new().limit(1),
                    )
                    .await
            })
            .await?
            .ids()
            .first()
            .copied();
        let mut values = FieldValues::new()
            .with("name", subject.as_str())
            .with("subject", subject.as_str())
            .with(
                "body_html",
                wizard.get("body").cloned().unwrap_or(Value::Null),
            );
        if let Some(model_id) = model_id {
            values.insert("model_id", Value::Integer(model_id));
        }
        let template_id = environment
            .create(MailTemplate::NAME, vec![values])
            .await?
            .ids()[0];
        environment
            .browse(ComposeMessage::NAME, vec![wizard_id])
            .write(
                environment,
                FieldValues::new().with("template_id", template_id),
            )
            .await?;
        Ok(template_id)
    }
}
