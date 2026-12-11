use std::sync::Arc;

use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{SqlFragment, SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ModelSchema};
use sqlx::Row;

use crate::{
    AccessExplanation, GrantLoader, GrantRow, GrantVerdict, PermissionEngine, PermissionPolicy,
    PermissionSubject, SecurityError, UserContextLoader,
};

/// Answers "why can or can't this user do this": compiles the user's
/// rule, then evaluates every grant of the model on the record in one
/// query. Runs as the superuser.
pub struct PermissionExplainer;

impl PermissionExplainer {
    pub(crate) const ALLOWED: &'static str = "allowed";
    pub(crate) const DENIED: &'static str = "denied";

    pub async fn explain(
        environment: &mut Environment,
        engine: &Arc<PermissionEngine>,
        user_id: i64,
        model: &str,
        operation: &str,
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
        operation: &str,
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
                .filter(|verdict| verdict.effect == GrantRow::DENY)
                .map(|verdict| verdict.id)
                .collect();
            let reason = if prohibitions.is_empty() {
                "no_grant"
            } else {
                "prohibited"
            };
            (Self::DENIED, reason, prohibitions)
        } else if record_id.is_none() {
            (Self::ALLOWED, "granted", Self::allowing(&grants))
        } else if !in_company {
            (Self::DENIED, "company", Vec::new())
        } else {
            Self::record_decision(&grants)
        };
        Ok(AccessExplanation {
            user_id,
            model: model.to_owned(),
            operation: operation.to_owned(),
            record_id,
            decision: decision.to_owned(),
            reason: reason.to_owned(),
            deciding_grant_ids: deciding,
            grants,
            fields: permissions
                .field_access
                .restricted()
                .into_iter()
                .map(|(field, level)| (field.to_owned(), level.code().to_owned()))
                .collect(),
        })
    }

    fn verdict(grant: &GrantRow, subject: &PermissionSubject, operation: &str) -> GrantVerdict {
        let applies = match (grant.group_id, grant.user_id) {
            (None, None) => true,
            (group, user) => {
                group.is_some_and(|group| subject.group_ids.contains(&group))
                    || user == Some(subject.user_id)
            }
        };
        GrantVerdict {
            id: grant.id,
            name: grant.name.clone(),
            effect: grant.effect.clone(),
            group_id: grant.group_id,
            user_id: grant.user_id,
            operations: grant.operations.clone(),
            scope: grant.scope.clone(),
            domain: grant.domain.clone(),
            applies,
            covers: grant.covers(operation),
            matches: None,
        }
    }

    /// Fills `matches` on the record; returns whether the record
    /// passes the company rule.
    async fn evaluate(
        environment: &mut Environment,
        policy: &PermissionPolicy,
        model: &str,
        operation: &str,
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
                .await;
            let Ok(fragment) = fragment else {
                continue;
            };
            columns.push(Self::column(&fragment, &mut parameters));
            slots.push(position);
        }
        let id = parameters.push_value(&FieldKind::Integer, &Value::Integer(record_id))?;
        let sql = format!(
            "SELECT {} FROM {} {alias} WHERE {alias}.\"id\" = {id}",
            columns.join(", "),
            SqlIdentifier::quote(&schema.table)?,
            alias = SqlFragment::ALIAS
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
            parameters.append(fragment, SqlFragment::ALIAS)
        )
    }

    fn company_column(
        schema: &ModelSchema,
        subject: &PermissionSubject,
        parameters: &mut SqlParameters,
    ) -> Result<String, SecurityError> {
        if !schema.has_field(ModelSchema::COMPANY_ID) {
            return Ok("TRUE".to_owned());
        }
        let column = SqlIdentifier::qualified(SqlFragment::ALIAS, ModelSchema::COMPANY_ID)?;
        let companies = parameters.push_ids(&subject.company_ids);
        Ok(format!("({column} IS NULL OR {column} = ANY({companies}))"))
    }

    fn allowing(grants: &[GrantVerdict]) -> Vec<i64> {
        grants
            .iter()
            .filter(|verdict| {
                verdict.applies && verdict.covers && verdict.effect == GrantRow::ALLOW
            })
            .map(|verdict| verdict.id)
            .collect()
    }

    /// The decision on a record from the evaluated grants.
    fn record_decision(grants: &[GrantVerdict]) -> (&'static str, &'static str, Vec<i64>) {
        let active: Vec<&GrantVerdict> = grants
            .iter()
            .filter(|verdict| verdict.applies && verdict.covers)
            .collect();
        let refusing: Vec<i64> = active
            .iter()
            .filter(|verdict| {
                (verdict.effect == GrantRow::DENY && verdict.matches == Some(true))
                    || (verdict.effect == GrantRow::RESTRICT && verdict.matches == Some(false))
            })
            .map(|verdict| verdict.id)
            .collect();
        if !refusing.is_empty() {
            return (Self::DENIED, "prohibited", refusing);
        }
        let in_scope: Vec<i64> = active
            .iter()
            .filter(|verdict| verdict.effect == GrantRow::ALLOW && verdict.matches == Some(true))
            .map(|verdict| verdict.id)
            .collect();
        if in_scope.is_empty() {
            (Self::DENIED, "outside_scope", Vec::new())
        } else {
            (Self::ALLOWED, "granted", in_scope)
        }
    }
}
