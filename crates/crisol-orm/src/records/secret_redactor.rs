use serde_json::{Map, Value as Json};

use crate::ModelSchema;

/// Keeps passwords and credentials out of what the server logs about a
/// change (`audit.log`): every value of a sensitive or secret field, every
/// value under a key that names a credential (`password`, `new_password`,
/// `api_key`...) at any depth, and the value of a key/value record
/// (`ir.config_parameter`) whose key names one, become `REDACTED`.
pub struct SecretRedactor;

impl SecretRedactor {
    pub const REDACTED: &'static str = "***";
    /// Parts of a name that make it a credential.
    pub const CREDENTIAL_MARKERS: [&'static str; 10] = [
        "password",
        "passwd",
        "secret",
        "token",
        "api_key",
        "apikey",
        "auth_header",
        "authorization",
        "private_key",
        "credential",
    ];
    /// The fields of a key/value record.
    pub const KEY_FIELD: &'static str = "key";
    pub const VALUE_FIELD: &'static str = "value";

    /// Whether a field, argument or parameter name names a credential.
    pub fn names_credential(name: &str) -> bool {
        let name = name.to_ascii_lowercase();
        Self::CREDENTIAL_MARKERS
            .iter()
            .any(|marker| name.contains(marker))
    }

    /// Whether the model keeps settings as key/value records, whose value
    /// is a credential when the key names one.
    pub fn is_key_value(schema: &ModelSchema) -> bool {
        schema.has_field(Self::KEY_FIELD) && schema.has_field(Self::VALUE_FIELD)
    }

    /// The change without credentials. `schema` is the changed model, whose
    /// fields are the keys of the top level (of each row, for imports);
    /// `secret_value` redacts the
    /// value of a key/value record whose key (read by the caller) names a
    /// credential.
    pub fn redact(schema: Option<&ModelSchema>, changes: &Json, secret_value: bool) -> Json {
        let entries = match changes {
            Json::Object(entries) => entries,
            Json::Array(rows) => {
                return Json::Array(
                    rows.iter()
                        .map(|row| Self::redact(schema, row, secret_value))
                        .collect(),
                );
            }
            other => return Self::redact_nested(other),
        };
        let secret_value = secret_value
            || entries
                .get(Self::KEY_FIELD)
                .and_then(Json::as_str)
                .is_some_and(Self::names_credential);
        let mut redacted = Map::with_capacity(entries.len());
        for (name, value) in entries {
            let confidential_field = schema
                .and_then(|schema| schema.field(name).ok())
                .is_some_and(|field| field.is_confidential());
            let secret = confidential_field
                || Self::names_credential(name)
                || (secret_value && name == Self::VALUE_FIELD);
            redacted.insert(
                name.clone(),
                if secret {
                    Json::String(Self::REDACTED.to_owned())
                } else {
                    Self::redact_nested(value)
                },
            );
        }
        Json::Object(redacted)
    }

    /// Method arguments and nested values: credentials by key name only.
    fn redact_nested(value: &Json) -> Json {
        match value {
            Json::Object(entries) => Json::Object(
                entries
                    .iter()
                    .map(|(name, value)| {
                        let value = if Self::names_credential(name) {
                            Json::String(Self::REDACTED.to_owned())
                        } else {
                            Self::redact_nested(value)
                        };
                        (name.clone(), value)
                    })
                    .collect(),
            ),
            Json::Array(items) => Json::Array(items.iter().map(Self::redact_nested).collect()),
            other => other.clone(),
        }
    }
}
