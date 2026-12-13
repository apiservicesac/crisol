use std::sync::Arc;

use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{SqlFragment, SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ModelSchema, Operation};
use sqlx::Row;

use crate::{
    AccessDecision, AccessExplanation, AccessReason, GrantEffect, GrantLoader, GrantRow,
    GrantVerdict, PermissionEngine, PermissionPolicy, PermissionSubject, SecurityError,
    UserContextLoader,
};
use crisol_orm::sql::TableAlias;

pub struct PermissionExplainer;

impl PermissionExplainer {
    pub async fn explain(
        environment: &mut Environment,
        engine: &Arc<PermissionEngine>,
        user_id: i64,
        model: &str,
        operation: &Operation,
        record_id: Option<i64>,
    ) -> Result<AccessExplanation, SecurityError> {
        environment
            .as_superuser(async |environment| {
                Self::explain_unchecked(environment, engine, user_id, model, operation, record_id)
                    .await
            })
            .await
    }

    async fn explain_unchecked(
        environment: &mut Environment,
        engine: &Arc<PermissionEngine>,
        user_id: i64,
        model: &str,
        operation: &Operation,
        record_id: Option<i64>,
    ) -> Result<AccessExplanation, SecurityError> {
        let user = UserContextLoader::load(environment, user_id).await?;
        let policy = engine.policy(environment, &user).await?;
        let subject = policy.subject().clone();
        let rule = policy.rule_at(environment, model, operation, 0).await?;
        let permissions = policy.model_permissions(environment, model).await?;
        let mut grants: Vec<GrantVerdict> = GrantLoader::for_model(environment, model)
            .await?
            .into_iter()
            .map(|grant| Self::verdict(&grant, &subject, operation))
            .collect();
        let mut in_company = true;
        if let Some(record_id) = record_id {
            in_company = Self::evaluate(
                environment,
                &policy,
                model,
                operation,
                record_id,
                &mut grants,
            )
            .await?;
        }
        let applicable = |verdict: &&GrantVerdict| verdict.applies && verdict.covers;
        let (decision, reason, deciding) = if !rule.allowed {
            let prohibitions: Vec<i64> = grants
                .iter()
                .filter(applicable)
                .filter(|verdict| verdict.effect == GrantEffect::Deny)
                .map(|verdict| verdict.id)
                .collect();
            let reason = if prohibitions.is_empty() {
                AccessReason::NoGrant
            } else {
                AccessReason::Prohibited
            };
            (AccessDecision::Denied, reason, prohibitions)
        } else if record_id.is_none() {
            (
                AccessDecision::Allowed,
                AccessReason::Granted,
                Self::allowing(&grants),
            )
        } else if !in_company {
            (AccessDecision::Denied, AccessReason::Company, Vec::new())
        } else {
            Self::record_decision(&grants)
        };
        Ok(AccessExplanation {
            user_id,
            model: model.to_owned(),
            operation: operation.clone(),
            record_id,
            decision,
            reason,
            deciding_grant_ids: deciding,
            grants,
            fields: permissions
                .field_access
                .restricted()
                .into_iter()
                .map(|(field, level)| (field.to_owned(), level))
                .collect(),
        })
    }

    fn verdict(
        grant: &GrantRow,
        subject: &PermissionSubject,
        operation: &Operation,
    ) -> GrantVerdict {
        let applies = match (grant.group_id, grant.user_id) {
            (None, None) => true,
            (group, user) => {
                group.is_some_and(|group| subject.user.group_ids.contains(&group))
                    || user == Some(subject.user.user_id)
            }
        };
        GrantVerdict {
            id: grant.id,
            name: grant.name.clone(),
            effect: grant.effect,
            group_id: grant.group_id,
            user_id: grant.user_id,
            operations: grant.operations.clone(),
            scope: grant.scope.kind(),
            domain: grant.domain.as_ref().map(|domain| domain.text().to_owned()),
            applies,
            covers: grant.covers(operation),
            matches: None,
        }
    }

    async fn evaluate(
        environment: &mut Environment,
        policy: &PermissionPolicy,
        model: &str,
        operation: &Operation,
        record_id: i64,
        verdicts: &mut [GrantVerdict],
    ) -> Result<bool, SecurityError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let grants = GrantLoader::for_model(environment, model).await?;
        let mut parameters = SqlParameters::new();
        let mut columns = vec![Self::company_column(
            schema,
            policy.subject(),
            &mut parameters,
        )?];
        let mut slots = Vec::new();
        for (position, grant) in grants.iter().enumerate() {
            if !verdicts[position].covers {
                continue;
            }
            let fragment = policy
                .grant_records(environment, model, operation, grant)
                .await?;
            columns.push(Self::column(&fragment, &mut parameters));
            slots.push(position);
        }
        let id = parameters.push_value(&FieldKind::Integer, &Value::Integer(record_id))?;
        let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
        let sql = format!(
            "SELECT {} FROM {} {alias} WHERE {alias}.{id_column} = {id}",
            columns.join(", "),
            SqlIdentifier::quote(schema.table())?,
            alias = TableAlias::RULE_TARGET
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let row = rows.first().ok_or_else(|| {
            SecurityError::Orm(crisol_orm::OrmError::MissingRecords {
                model: model.to_owned(),
                ids: vec![record_id],
            })
        })?;
        for (offset, position) in slots.into_iter().enumerate() {
            let value: Option<bool> = row.try_get(offset + 1)?;
            verdicts[position].matches = Some(value.unwrap_or(false));
        }
        Ok(row.try_get::<Option<bool>, _>(0)?.unwrap_or(false))
    }

    fn column(fragment: &SqlFragment, parameters: &mut SqlParameters) -> String {
        format!(
            "COALESCE(({}), FALSE)",
            parameters.append(fragment, TableAlias::RULE_TARGET)
        )
    }

    fn company_column(
        schema: &ModelSchema,
        subject: &PermissionSubject,
        parameters: &mut SqlParameters,
    ) -> Result<String, SecurityError> {
        let Some(company_field) = schema.company_field() else {
            return Ok("TRUE".to_owned());
        };
        let column = SqlIdentifier::qualified(TableAlias::RULE_TARGET, company_field)?;
        let companies = parameters.push_ids(&subject.user.company_ids);
        Ok(format!("({column} IS NULL OR {column} = ANY({companies}))"))
    }

    fn allowing(grants: &[GrantVerdict]) -> Vec<i64> {
        grants
            .iter()
            .filter(|verdict| {
                verdict.applies && verdict.covers && verdict.effect == GrantEffect::Allow
            })
            .map(|verdict| verdict.id)
            .collect()
    }

    fn record_decision(grants: &[GrantVerdict]) -> (AccessDecision, AccessReason, Vec<i64>) {
        let active: Vec<&GrantVerdict> = grants
            .iter()
            .filter(|verdict| verdict.applies && verdict.covers)
            .collect();
        let refusing: Vec<i64> = active
            .iter()
            .filter(|verdict| {
                (verdict.effect == GrantEffect::Deny && verdict.matches == Some(true))
                    || (verdict.effect == GrantEffect::Restrict && verdict.matches == Some(false))
            })
            .map(|verdict| verdict.id)
            .collect();
        if !refusing.is_empty() {
            return (AccessDecision::Denied, AccessReason::Prohibited, refusing);
        }
        let in_scope: Vec<i64> = active
            .iter()
            .filter(|verdict| verdict.effect == GrantEffect::Allow && verdict.matches == Some(true))
            .map(|verdict| verdict.id)
            .collect();
        if in_scope.is_empty() {
            (
                AccessDecision::Denied,
                AccessReason::OutsideScope,
                Vec::new(),
            )
        } else {
            (AccessDecision::Allowed, AccessReason::Granted, in_scope)
        }
    }
}
