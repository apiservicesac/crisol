use crisol_orm::Environment;
use crisol_orm::sql::{ColumnValues, SqlFragment, SqlIdentifier, SqlParameters};

use crate::{GrantCompiler, PermissionPolicy, PredicateAlgebra, SecurityError};

/// The records whose record reference (`res_model`, `res_id`) points at a
/// record the user's rule of its model lets through, for the `related`
/// scope on a `Many2oneReference` and for attachments: `res_model =
/// 'res.partner' AND res_id IN (SELECT id FROM res_partner WHERE <rule>)`,
/// every model whose rule holds for all its records grouped into one
/// `res_model = ANY(..)`. Reading needs the record's `read` rule, anything
/// else its `write` rule (Odoo's `_check_access` of attachments, messages,
/// followers and activities).
///
/// Models that hold record references themselves (attachments, messages,
/// followers, activities) are never documents: their rules follow other
/// records, and following them would loop.
pub(crate) struct DocumentRule;

impl DocumentRule {
    pub(crate) async fn predicate(
        policy: &PermissionPolicy,
        environment: &mut Environment,
        own_model: &str,
        id_field: &str,
        model_field: &str,
        operation: &str,
        depth: usize,
    ) -> Result<SqlFragment, SecurityError> {
        let registry = environment.registry().clone();
        let record_operation = GrantCompiler::parent_operation(operation);
        let res_model = SqlIdentifier::qualified(SqlFragment::ALIAS, model_field)?;
        let res_id = SqlIdentifier::qualified(SqlFragment::ALIAS, id_field)?;
        let mut unrestricted = Vec::new();
        let mut parts = Vec::new();
        for schema in registry.models() {
            let references_records = schema
                .fields()
                .iter()
                .any(|field| field.model_field.is_some());
            if schema.name == own_model || references_records {
                continue;
            }
            let rule = policy
                .rule_at(environment, &schema.name, record_operation, depth + 1)
                .await?;
            if !rule.allowed {
                continue;
            }
            let Some(record_predicate) = rule.record_predicate() else {
                unrestricted.push(schema.name.clone());
                continue;
            };
            let mut parameters = SqlParameters::new();
            let model = parameters.push_text(&schema.name);
            let condition = parameters.append(record_predicate, GrantCompiler::RELATED_ALIAS);
            parts.push(SqlFragment::new(
                format!(
                    "({res_model} = {model} AND {res_id} IN (SELECT {alias}.\"id\" FROM {table} {alias} WHERE COALESCE(({condition}), FALSE)))",
                    alias = GrantCompiler::RELATED_ALIAS,
                    table = SqlIdentifier::quote(&schema.table)?,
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
