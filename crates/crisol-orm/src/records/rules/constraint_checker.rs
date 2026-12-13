use std::collections::BTreeSet;

use crisol_core::ConstraintDefinition;

use crate::records::ReadExecutor;
use crate::{Environment, ModelSchema, OrmError};

pub(crate) struct ConstraintChecker;

impl ConstraintChecker {
    pub(crate) async fn check(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        changed: Option<&BTreeSet<String>>,
    ) -> Result<(), OrmError> {
        if ids.is_empty() {
            return Ok(());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let triggered: Vec<&ConstraintDefinition> = schema
            .constraints
            .iter()
            .filter(|constraint| {
                changed.is_none_or(|changed| {
                    constraint
                        .fields
                        .iter()
                        .any(|field_name| changed.contains(field_name))
                })
            })
            .collect();
        if triggered.is_empty() {
            return Ok(());
        }
        let mut field_names: BTreeSet<&str> = BTreeSet::from([ModelSchema::ID]);
        for constraint in &triggered {
            field_names.extend(constraint.fields.iter().map(String::as_str));
        }
        let field_names: Vec<&str> = field_names.into_iter().collect();
        let records = ReadExecutor::read_unchecked(environment, model, ids, &field_names).await?;
        for constraint in triggered {
            constraint
                .checker
                .check(&records)
                .map_err(|message| environment.user_error(message))?;
        }
        Ok(())
    }
}
