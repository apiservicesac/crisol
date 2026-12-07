use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, SecretRedactor};
use serde_json::Value as Json;

use crate::ApiError;

/// Writes one `audit.log` entry per API change, without credentials
/// (`SecretRedactor`); the entries of a write on many records are created
/// together.
pub(crate) struct AuditRecorder;

impl AuditRecorder {
    pub(crate) const MODEL: &'static str = "audit.log";

    pub(crate) async fn record(
        environment: &mut Environment,
        model: &str,
        record_ids: &[i64],
        operation: &str,
        method: Option<&str>,
        changes: Json,
    ) -> Result<(), ApiError> {
        let entry = Self::entry(environment, model, record_ids, operation, method, changes).await?;
        Self::create(environment, vec![entry]).await
    }

    /// The entry of a change, its credentials redacted.
    async fn entry(
        environment: &mut Environment,
        model: &str,
        record_ids: &[i64],
        operation: &str,
        method: Option<&str>,
        changes: Json,
    ) -> Result<FieldValues, ApiError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model).ok();
        let secret_value = match schema {
            Some(schema)
                if SecretRedactor::is_key_value(schema)
                    && changes.get(SecretRedactor::VALUE_FIELD).is_some()
                    && changes.get(SecretRedactor::KEY_FIELD).is_none() =>
            {
                Self::keys_name_credential(environment, model, record_ids).await?
            }
            _ => false,
        };
        let changes = SecretRedactor::redact(schema, &changes, secret_value);
        let mut entry = FieldValues::new()
            .with("model", model)
            .with("record_ids", Value::Json(Json::from(record_ids.to_vec())))
            .with("operation", operation)
            .with("changes", Value::Json(changes));
        if let Some(user_id) = environment.user_id() {
            entry = entry.with("user_id", user_id);
        }
        if let Some(method) = method {
            entry = entry.with("method", method);
        }
        Ok(entry)
    }

    /// Creates the entries in one create, as the superuser.
    async fn create(
        environment: &mut Environment,
        entries: Vec<FieldValues>,
    ) -> Result<(), ApiError> {
        if entries.is_empty() {
            return Ok(());
        }
        let created = environment
            .as_superuser(async |environment| environment.create(Self::MODEL, entries).await)
            .await;
        created?;
        Ok(())
    }

    /// Whether one of the key/value records has a key naming a credential.
    async fn keys_name_credential(
        environment: &mut Environment,
        model: &str,
        record_ids: &[i64],
    ) -> Result<bool, ApiError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(model, record_ids.to_vec())
                    .read(environment, &[SecretRedactor::KEY_FIELD])
                    .await
            })
            .await;
        Ok(rows?.iter().any(|row| {
            row.get(SecretRedactor::KEY_FIELD)
                .and_then(Value::as_text)
                .is_some_and(SecretRedactor::names_credential)
        }))
    }

    /// One entry per record with `{ field: { "old": ..., "new": ... } }` for
    /// every field whose value really changed, so the history can show both.
    pub(crate) async fn record_changes(
        environment: &mut Environment,
        model: &str,
        previous_records: &[FieldValues],
        written: &FieldValues,
    ) -> Result<(), ApiError> {
        let mut entries = Vec::with_capacity(previous_records.len());
        for previous in previous_records {
            let mut changes = serde_json::Map::new();
            for (field_name, new_value) in written.iter() {
                let old_value = previous.get(field_name).unwrap_or(&Value::Null);
                if old_value != new_value {
                    changes.insert(field_name.to_owned(), serde_json::json!({ "old": old_value.to_json(), "new": new_value.to_json() }));
                }
            }
            if changes.is_empty() {
                continue;
            }
            let record_id = previous
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            entries.push(
                Self::entry(
                    environment,
                    model,
                    &[record_id],
                    "write",
                    None,
                    Json::Object(changes),
                )
                .await?,
            );
        }
        Self::create(environment, entries).await
    }
}
