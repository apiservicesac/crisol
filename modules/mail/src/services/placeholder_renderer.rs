use crisol_core::{CrisolError, FieldDefinition, FieldKind, Value};
use crisol_orm::{Environment, ModelSchema, OrmError};
use serde_json::Value as Json;

use super::{EmailLayout, RenderFuture, TemplateRenderer};

/// The minimal, safe template language of this phase: `{{ object.name }}`
/// inserts a field of the record (through many2one fields:
/// `{{ object.partner_id.email }}`, a many2one showing its name) and
/// `{{ ctx.signup_url }}` a value given by the caller. Nothing else runs:
/// an unknown expression is an error, never code.
pub struct PlaceholderRenderer;

impl PlaceholderRenderer {
    pub const OPEN: &'static str = "{{";
    pub const CLOSE: &'static str = "}}";
    pub const OBJECT: &'static str = "object";
    pub const CONTEXT: &'static str = "ctx";

    async fn render_text(
        environment: &mut Environment,
        text: &str,
        model: &str,
        res_id: i64,
        context: &Json,
        escape: bool,
    ) -> Result<String, OrmError> {
        let mut rendered = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find(Self::OPEN) {
            rendered.push_str(&rest[..start]);
            let after = &rest[start + Self::OPEN.len()..];
            let end = after.find(Self::CLOSE).ok_or_else(|| {
                CrisolError::Validation(format!("Unclosed placeholder in template: {rest}"))
            })?;
            let expression = after[..end].trim();
            let value = Self::evaluate(environment, expression, model, res_id, context).await?;
            if escape {
                rendered.push_str(&EmailLayout::escape(&value));
            } else {
                rendered.push_str(&value);
            }
            rest = &after[end + Self::CLOSE.len()..];
        }
        rendered.push_str(rest);
        Ok(rendered)
    }

    async fn evaluate(
        environment: &mut Environment,
        expression: &str,
        model: &str,
        res_id: i64,
        context: &Json,
    ) -> Result<String, OrmError> {
        let mut path = expression.split('.');
        match path.next() {
            Some(Self::OBJECT) => {
                let fields: Vec<&str> = path.collect();
                Self::field_path(environment, model, res_id, &fields).await
            }
            Some(Self::CONTEXT) => {
                let mut value = context;
                for key in path {
                    value = value.get(key).unwrap_or(&Json::Null);
                }
                Ok(match value {
                    Json::Null | Json::Bool(false) => String::new(),
                    Json::String(text) => text.clone(),
                    other => other.to_string(),
                })
            }
            _ => Err(CrisolError::Validation(format!(
                "Unknown placeholder `{{{{ {expression} }}}}`: use object.<field> or ctx.<key>."
            ))
            .into()),
        }
    }

    /// The value at the end of a path of fields, read as the superuser.
    async fn field_path(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        fields: &[&str],
    ) -> Result<String, OrmError> {
        let registry = environment.registry().clone();
        let mut current_model = model.to_owned();
        let mut current_id = res_id;
        for (position, field_name) in fields.iter().enumerate() {
            let schema = registry.model(&current_model)?;
            let field = schema.field(field_name)?;
            environment.enter_sudo();
            let rows = environment
                .browse(&current_model, vec![current_id])
                .read(environment, &[field_name])
                .await;
            environment.leave_sudo();
            let value = rows?
                .into_iter()
                .next()
                .and_then(|mut row| row.remove(field_name))
                .unwrap_or(Value::Null);
            let last = position + 1 == fields.len();
            match (Self::comodel(field), value) {
                (_, Value::Null) => return Ok(String::new()),
                (Some(comodel), Value::Integer(id)) if last => {
                    return Ok(environment
                        .display_names(&comodel, &[id])
                        .await?
                        .remove(&id)
                        .unwrap_or_default());
                }
                (Some(comodel), Value::Integer(id)) => {
                    current_model = comodel;
                    current_id = id;
                }
                (_, value) if last => {
                    return Ok(match value {
                        Value::Text(text) => text,
                        other => other.to_json().to_string(),
                    });
                }
                _ => {
                    return Err(CrisolError::Validation(format!(
                        "`{field_name}` is not a many2one: the placeholder cannot go through it."
                    ))
                    .into());
                }
            }
        }
        Ok(String::new())
    }
}

impl PlaceholderRenderer {
    /// The model a field points at: a many2one's comodel, or the users of
    /// `create_uid` and `write_uid`, which Crisol keeps as plain ids.
    fn comodel(field: &FieldDefinition) -> Option<String> {
        match &field.kind {
            FieldKind::Many2one { comodel, .. } => Some(comodel.clone()),
            _ if matches!(
                field.name.as_str(),
                ModelSchema::CREATE_UID | ModelSchema::WRITE_UID
            ) =>
            {
                Some(ModelSchema::USER_MODEL.to_owned())
            }
            _ => None,
        }
    }
}

impl TemplateRenderer for PlaceholderRenderer {
    fn render<'a>(
        &'a self,
        environment: &'a mut Environment,
        text: &'a str,
        model: &'a str,
        res_id: i64,
        context: &'a Json,
        escape: bool,
    ) -> RenderFuture<'a> {
        Box::pin(Self::render_text(
            environment,
            text,
            model,
            res_id,
            context,
            escape,
        ))
    }
}
