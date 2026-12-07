use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, OrmError, SecretRedactor};
use serde_json::Value as Json;

use crate::models::AuditEntry;

/// Writes `audit.log` entries without credentials (`SecretRedactor`): who
/// did what to which records, with the values sent or changed. The entries
/// of a change on many records are created together, as the superuser.
pub struct AuditTrail;

impl AuditTrail {
    pub const CREATE: &'static str = "create";
    pub const WRITE: &'static str = "write";
    pub const UNLINK: &'static str = "unlink";
    pub const CALL: &'static str = "call";

    /// One entry for a change of `record_ids`.
    pub async fn record(
        environment: &mut Environment,
        model: &str,
        record_ids: &[i64],
        operation: &str,
        method: Option<&str>,
        changes: Json,
    ) -> Result<(), OrmError> {
        let entry = Self::entry(environment, model, record_ids, operation, method, changes).await?;
        Self::create(environment, vec![entry]).await
    }

    /// One entry per record with `{ field: { "old": ..., "new": ... } }` for
    /// every field whose value really changed, so the history shows both.
    pub async fn record_changes(
        environment: &mut Environment,
        model: &str,
        previous_records: &[FieldValues],
        written: &FieldValues,
    ) -> Result<(), OrmError> {
        let mut entries = Vec::with_capacity(previous_records.len());
        for previous in previous_records {
            let mut changes = serde_json::Map::new();
            for (field_name, new_value) in written.iter() {
                let Some(old_value) = previous.get(field_name) else {
                    continue;
                };
                if old_value != new_value {
                    changes.insert(
                        field_name.to_owned(),
                        serde_json::json!({ "old": old_value.to_json(), "new": new_value.to_json() }),
                    );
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
                    Self::WRITE,
                    None,
                    Json::Object(changes),
                )
                .await?,
            );
        }
        Self::create(environment, entries).await
    }

    /// The values of created records, without file contents: one object, or
    /// a list when several records were created together.
    pub fn created_values(values: &[FieldValues]) -> Json {
        let mut rows: Vec<Json> = values
            .iter()
            .map(|row| {
                Json::Object(
                    row.iter()
                        .filter(|(_, value)| !matches!(value, Value::Bytes(_)))
                        .map(|(field_name, value)| (field_name.to_owned(), value.to_json()))
                        .collect(),
                )
            })
            .collect();
        match rows.len() {
            1 => rows.remove(0),
            _ => Json::Array(rows),
        }
    }

    /// The entry of a change, its credentials redacted.
    async fn entry(
        environment: &mut Environment,
        model: &str,
        record_ids: &[i64],
        operation: &str,
        method: Option<&str>,
        changes: Json,
    ) -> Result<FieldValues, OrmError> {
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

    async fn create(
        environment: &mut Environment,
        entries: Vec<FieldValues>,
    ) -> Result<(), OrmError> {
        if entries.is_empty() {
            return Ok(());
        }
        environment
            .as_superuser(async |environment| environment.create(AuditEntry::NAME, entries).await)
            .await?;
        Ok(())
    }

    /// Whether one of the key/value records has a key naming a credential.
    async fn keys_name_credential(
        environment: &mut Environment,
        model: &str,
        record_ids: &[i64],
    ) -> Result<bool, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(model, record_ids.to_vec())
                    .read(environment, &[SecretRedactor::KEY_FIELD])
                    .await
            })
            .await?;
        Ok(rows.iter().any(|row| {
            row.get(SecretRedactor::KEY_FIELD)
                .and_then(Value::as_text)
                .is_some_and(SecretRedactor::names_credential)
        }))
    }
}
