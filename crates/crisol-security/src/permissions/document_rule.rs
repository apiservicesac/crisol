use crisol_orm::sql::{ColumnValues, SqlFragment, SqlIdentifier, SqlParameters};
use crisol_orm::{Environment, Operation};

use crate::{PermissionPolicy, PredicateAlgebra, SecurityError};
use crisol_orm::ModelSchema;
use crisol_orm::sql::TableAlias;

pub struct DocumentRule;

impl DocumentRule {
    pub fn record_operation(operation: &Operation) -> Operation {
        match operation {
            Operation::Read | Operation::Export | Operation::Print => Operation::Read,
            _ => Operation::Write,
        }
    }

    pub async fn predicate(
        policy: &PermissionPolicy,
        environment: &mut Environment,
        own_model: &str,
        id_field: &str,
        model_field: &str,
        operation: &Operation,
        depth: usize,
    ) -> Result<SqlFragment, SecurityError> {
        let registry = environment.registry().clone();
        let record_operation = Self::record_operation(operation);
        let res_model = SqlIdentifier::qualified(TableAlias::RULE_TARGET, model_field)?;
        let res_id = SqlIdentifier::qualified(TableAlias::RULE_TARGET, id_field)?;
        let mut unrestricted = Vec::new();
        let mut parts = Vec::new();
        for schema in registry.models() {
            let references_records = schema
                .fields()
                .iter()
                .any(|field| field.model_field.is_some());
            if schema.name() == own_model || references_records {
                continue;
            }
            let rule = policy
                .rule_at(environment, schema.name(), &record_operation, depth + 1)
                .await?;
            if !rule.allowed {
                continue;
            }
            let Some(record_predicate) = rule.record_predicate() else {
                unrestricted.push(schema.name().to_owned());
                continue;
            };
            let mut parameters = SqlParameters::new();
            let model = parameters.push_text(schema.name());
            let condition = parameters.append(record_predicate, TableAlias::RELATED);
            let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
            parts.push(SqlFragment::new(
                format!(
                    "({res_model} = {model} AND {res_id} IN (SELECT {alias}.{id_column} FROM {table} {alias} WHERE COALESCE(({condition}), FALSE)))",
                    alias = TableAlias::RELATED,
                    table = SqlIdentifier::quote(schema.table())?,
                ),
                parameters,
            ));
        }
        if !unrestricted.is_empty() {
            let mut parameters = SqlParameters::new();
            let models = parameters.push_array(ColumnValues::Text(
                unrestricted.into_iter().map(Some).collect(),
            ));
            parts.push(SqlFragment::new(
                format!("({res_model} = ANY({models}) AND {res_id} IS NOT NULL)"),
                parameters,
            ));
        }
        Ok(PredicateAlgebra::any(&parts))
    }
}
