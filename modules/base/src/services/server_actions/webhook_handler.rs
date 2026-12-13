use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_loader::ReflectedField;
use crisol_orm::{Environment, OrmError};
use crisol_transport::{HttpClient, HttpRequest};
use serde_json::{Map, Value as Json};

use super::ServerActionHandler;

pub struct WebhookHandler;

impl WebhookHandler {
    async fn send(
        environment: &mut Environment,
        action: &FieldValues,
        model: &str,
        ids: &[i64],
    ) -> Result<Option<Json>, OrmError> {
        let Some(url) = action
            .get("webhook_url")
            .and_then(Value::as_text)
            .filter(|url| !url.trim().is_empty())
            .map(str::to_owned)
        else {
            return Ok(None);
        };
        let fields = Self::field_names(environment, action).await?;
        let label = format!(
            "{}(#{})",
            action
                .get("name")
                .and_then(Value::as_text)
                .unwrap_or_default(),
            action
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default()
        );
        let names: Vec<&str> = fields.iter().map(String::as_str).collect();
        let rows = environment
            .browse(model, ids.to_vec())
            .read(environment, &names)
            .await?;
        for row in rows {
            let mut payload = Map::new();
            payload.insert("_action".to_owned(), Json::String(label.clone()));
            payload.insert(
                "_id".to_owned(),
                row.get("id").map_or(Json::Null, Value::to_json),
            );
            payload.insert("_model".to_owned(), Json::String(model.to_owned()));
            for name in &fields {
                payload.insert(
                    name.clone(),
                    row.get(name).map_or(Json::Null, Value::to_json),
                );
            }
            let request = HttpRequest::new("POST", &url).json(&Json::Object(payload));
            if let Err(failure) = HttpClient::send(&request).await {
                tracing::warn!(url = %url, error = %failure, "the webhook of a server action failed");
            }
        }
        Ok(None)
    }

    async fn field_names(
        environment: &mut Environment,
        action: &FieldValues,
    ) -> Result<Vec<String>, OrmError> {
        let Some(Value::Ids(field_ids)) = action.get("webhook_field_ids") else {
            return Ok(Vec::new());
        };
        let field_ids = field_ids.clone();
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(ReflectedField::NAME, field_ids)
                    .read(environment, &["name"])
                    .await
            })
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| row.get("name").and_then(Value::as_text))
            .map(str::to_owned)
            .collect())
    }
}

impl ServerActionHandler for WebhookHandler {
    fn state(&self) -> &'static str {
        "webhook"
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        action: &'a FieldValues,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<Option<Json>, OrmError>> {
        Box::pin(Self::send(environment, action, model, ids))
    }
}
