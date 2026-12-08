use std::sync::Arc;

use sqlx::Row;

use super::AccessRule;
use crate::records::CompanyRule;
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError};

/// Checks that records may go through some operations: the multi-company
/// rule always, and the access policy's rules when the environment enforces
/// them. Both are one query; nothing runs when no rule restricts records.
pub(crate) struct RecordGuard;

impl RecordGuard {
    pub(crate) const ALIAS: &'static str = "r0";

    /// The rules of the operations, failing on one the user may not do at
    /// all. Empty when the environment does not enforce access.
    pub(crate) async fn rules(
        environment: &mut Environment,
        model: &str,
        operations: &[&str],
    ) -> Result<Vec<Arc<AccessRule>>, OrmError> {
        let mut rules = Vec::with_capacity(operations.len());
        for operation in operations {
            if let Some(rule) = environment.access_rule(model, operation).await? {
                if !rule.allowed {
                    return Err(OrmError::OperationDenied {
                        model: model.to_owned(),
                        operation: (*operation).to_owned(),
                    });
                }
                rules.push(rule);
            }
        }
        Ok(rules)
    }

    /// Fails unless every record passes the company rule and the rules.
    pub(crate) async fn ensure(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        rules: &[Arc<AccessRule>],
    ) -> Result<(), OrmError> {
        if ids.is_empty() {
            return Ok(());
        }
        let denied = Self::outside(environment, model, ids, rules).await?;
        if denied.is_empty() {
            return Ok(());
        }
        Err(Self::refuse(model, rules, denied))
    }

    /// After a create or a write by a user: fails unless the records still
    /// meet the rules and the company rule, so nobody creates or moves a
    /// record into a company they are not in. No query when neither
    /// restricts records.
    pub(crate) async fn ensure_after(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        rules: &[Arc<AccessRule>],
    ) -> Result<(), OrmError> {
        if ids.is_empty() || !environment.enforces_access() {
            return Ok(());
        }
        let denied = Self::outside(environment, model, ids, rules).await?;
        if denied.is_empty() {
            return Ok(());
        }
        Err(Self::refuse(model, rules, denied))
    }

    /// The records that fail the company rule or one of the rules.
    async fn outside(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        rules: &[Arc<AccessRule>],
    ) -> Result<Vec<i64>, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut parameters = SqlParameters::new();
        let Some(condition) = Self::condition(environment, schema, rules, &mut parameters)? else {
            return Ok(Vec::new());
        };
        let placeholder = parameters.push_ids(ids);
        let sql = format!(
            "SELECT {alias}.\"id\" FROM {} {alias} WHERE {alias}.\"id\" = ANY({placeholder}) AND NOT ({condition})",
            SqlIdentifier::quote(&schema.table)?,
            alias = Self::ALIAS
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        rows.iter()
            .map(|row| row.try_get::<i64, _>(0).map_err(OrmError::from))
            .collect()
    }

    /// What a record (aliased `ALIAS`) must meet: the company rule and the
    /// rules; `None` when nothing restricts records.
    pub(crate) fn condition(
        environment: &Environment,
        schema: &ModelSchema,
        rules: &[Arc<AccessRule>],
        parameters: &mut SqlParameters,
    ) -> Result<Option<String>, OrmError> {
        let mut conditions = Vec::new();
        if let Some(company) = CompanyRule::condition(
            schema,
            Self::ALIAS,
            environment.context().company_ids(),
            parameters,
        )? {
            conditions.push(company);
        }
        for rule in rules {
            if let Some(predicate) = rule.record_predicate() {
                conditions.push(format!(
                    "COALESCE(({}), FALSE)",
                    parameters.append(predicate, Self::ALIAS)
                ));
            }
        }
        Ok((!conditions.is_empty()).then(|| conditions.join(" AND ")))
    }

    pub(crate) fn refuse(model: &str, rules: &[Arc<AccessRule>], ids: Vec<i64>) -> OrmError {
        OrmError::AccessDenied {
            model: model.to_owned(),
            operation: rules
                .iter()
                .map(|rule| rule.operation.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            ids,
        }
    }
}
