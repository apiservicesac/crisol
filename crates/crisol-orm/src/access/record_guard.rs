use std::sync::Arc;

use sqlx::Row;

use super::{AccessRule, Operation};
use crate::records::CompanyRule;
use crate::sql::TableAlias;
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError};

pub(crate) struct RecordGuard;

impl RecordGuard {
    pub(crate) async fn rules(
        environment: &mut Environment,
        model: &str,
        operations: &[Operation],
    ) -> Result<Vec<Arc<AccessRule>>, OrmError> {
        let mut rules = Vec::with_capacity(operations.len());
        for operation in operations {
            if let Some(rule) = environment.access_rule(model, operation).await? {
                if !rule.allowed {
                    return Err(OrmError::OperationDenied {
                        model: model.to_owned(),
                        operation: operation.clone(),
                    });
                }
                rules.push(rule);
            }
        }
        Ok(rules)
    }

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

    pub(crate) async fn ensure_after(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        rules: &[Arc<AccessRule>],
    ) -> Result<(), OrmError> {
        if !environment.enforces_access() {
            return Ok(());
        }
        Self::ensure(environment, model, ids, rules).await
    }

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
        let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
        let sql = format!(
            "SELECT {alias}.{id_column} FROM {} {alias} WHERE {alias}.{id_column} = ANY({placeholder}) AND NOT ({condition})",
            SqlIdentifier::quote(&schema.table)?,
            alias = TableAlias::GUARD
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        rows.iter()
            .map(|row| row.try_get::<i64, _>(0).map_err(OrmError::from))
            .collect()
    }

    pub(crate) fn condition(
        environment: &Environment,
        schema: &ModelSchema,
        rules: &[Arc<AccessRule>],
        parameters: &mut SqlParameters,
    ) -> Result<Option<String>, OrmError> {
        let mut conditions = Vec::new();
        if let Some(company) = CompanyRule::condition(
            schema,
            TableAlias::GUARD,
            environment.context().company_ids(),
            parameters,
        )? {
            conditions.push(company);
        }
        for rule in rules {
            if let Some(predicate) = rule.record_predicate() {
                conditions.push(format!(
                    "COALESCE(({}), FALSE)",
                    parameters.append(predicate, TableAlias::GUARD)
                ));
            }
        }
        Ok((!conditions.is_empty()).then(|| conditions.join(" AND ")))
    }

    pub(crate) fn refuse(model: &str, rules: &[Arc<AccessRule>], ids: Vec<i64>) -> OrmError {
        OrmError::AccessDenied {
            model: model.to_owned(),
            operations: rules.iter().map(|rule| rule.operation.clone()).collect(),
            ids,
        }
    }
}
