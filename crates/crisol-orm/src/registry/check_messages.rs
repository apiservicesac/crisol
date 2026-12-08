use std::collections::{BTreeMap, HashMap};

use crisol_core::CrisolError;

use super::ModelSchema;
use crate::sql::{ConstraintName, SqlIdentifier};

/// The messages of the models' SQL checks, by the constraint name the
/// database reports when one is violated.
pub(crate) struct CheckMessages;

impl CheckMessages {
    /// Messages of the SQL checks, by the constraint name used in the database.
    pub(crate) fn of(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<HashMap<String, String>, CrisolError> {
        let mut messages = HashMap::new();
        for schema in models.values() {
            for check in &schema.checks {
                SqlIdentifier::quote(&check.name)?;
                messages.insert(
                    ConstraintName::of(&schema.table, &check.name, ConstraintName::CHECK_SUFFIX),
                    check.message.clone(),
                );
            }
        }
        Ok(messages)
    }
}
