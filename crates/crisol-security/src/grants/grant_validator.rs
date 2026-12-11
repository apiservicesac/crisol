use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, FieldAccessLevel, Operation};
use sqlx::Row;

use crate::{GrantCompiler, GrantLoader, GrantRow, PermissionSubject, SecurityError};

/// Checks the active permissions a transaction creates or writes, so a
/// wrong model, field, operation or domain is refused when it is written
/// instead of failing later: every domain is compiled against its model.
/// Permissions written before are left alone, so the grants of models a
/// module no longer has do not block other changes.
pub(crate) struct GrantValidator;

impl GrantValidator {
    pub(crate) async fn validate(
        environment: &mut Environment,
        subject: &PermissionSubject,
    ) -> Result<(), SecurityError> {
        for grant in GrantLoader::changed(environment).await? {
            Self::validate_grant(environment, &grant, subject).await?;
        }
        Self::validate_field_access(environment).await
    }

    async fn validate_grant(
        environment: &mut Environment,
        grant: &GrantRow,
        subject: &PermissionSubject,
    ) -> Result<(), SecurityError> {
        let invalid = |reason: String| {
            SecurityError::InvalidPermission(format!("permission `{}`: {reason}", grant.name))
        };
        if !GrantRow::EFFECTS.contains(&grant.effect.as_str()) {
            return Err(invalid(format!("unknown effect `{}`", grant.effect)));
        }
        if !GrantRow::SCOPES.contains(&grant.scope.as_str()) {
            return Err(invalid(format!("unknown scope `{}`", grant.scope)));
        }
        if grant.operations.is_empty() {
            return Err(invalid("no operation".to_owned()));
        }
        if let Some(operation) = grant
            .operations
            .iter()
            .find(|operation| !Operation::is_valid_name(operation))
        {
            return Err(invalid(format!("invalid operation `{operation}`")));
        }
        if grant.model == Operation::ALL {
            if grant.scope == GrantCompiler::RELATED_SCOPE
                || grant
                    .domain
                    .as_deref()
                    .is_some_and(|domain| !matches!(domain.trim(), "" | "[]"))
            {
                return Err(invalid(
                    "a permission on every model takes no domain nor related scope".to_owned(),
                ));
            }
            return Ok(());
        }
        let registry = environment.registry().clone();
        let schema = registry
            .model(&grant.model)
            .map_err(|_| invalid(format!("unknown model `{}`", grant.model)))?;
        if grant.scope == GrantCompiler::RELATED_SCOPE {
            GrantCompiler::related_target(schema, grant)?;
        }
        GrantCompiler::domain(environment, schema, grant.domain.as_deref(), subject)
            .await
            .map_err(|error| invalid(error.to_string()))?;
        Ok(())
    }

    async fn validate_field_access(environment: &mut Environment) -> Result<(), SecurityError> {
        let rows = environment
            .fetch_all(SqlStatement::new(
                "SELECT \"model\", \"field\", \"level\" FROM \"crisol_field_access\" WHERE \"active\" AND \"write_date\" = now()".to_owned(),
                SqlParameters::new(),
            ))
            .await?;
        let registry = environment.registry().clone();
        for row in &rows {
            let (model, field, level): (String, String, String) =
                (row.try_get(0)?, row.try_get(1)?, row.try_get(2)?);
            let known = registry
                .model(&model)
                .is_ok_and(|schema| schema.has_field(&field));
            if !known || FieldAccessLevel::parse(&level).is_none() {
                return Err(SecurityError::InvalidPermission(format!(
                    "field access: `{model}.{field}` ({level}) does not exist"
                )));
            }
        }
        Ok(())
    }
}
