use std::collections::{BTreeMap, HashMap};

use crisol_core::{CodeTerm, CrisolError};

use crate::registry::ModelSchema;
use crate::sql::{ConstraintName, SqlIdentifier};

pub(crate) struct CheckMessages;

impl CheckMessages {
    pub(crate) fn of(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<HashMap<String, CodeTerm>, CrisolError> {
        let mut messages = HashMap::new();
        for schema in models.values() {
            for check in &schema.checks {
                SqlIdentifier::quote(&check.name)?;
                messages.insert(
                    ConstraintName::of(&schema.table, &check.name, ConstraintName::CHECK_SUFFIX),
                    check.message,
                );
            }
        }
        Ok(messages)
    }
}
