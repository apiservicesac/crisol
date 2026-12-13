use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, FieldAccessLevel};
use sqlx::Row;

use crate::{
    FieldPermission, GrantCompiler, GrantLoader, GrantRow, GrantScope, PermissionSubject,
    SecurityError,
};
use crisol_orm::ModelSchema;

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
        let invalid = |reason: String| GrantRow::invalid(&grant.name, reason);
        if grant.operations.is_empty() {
            return Err(invalid("no operation".to_owned()));
        }
        if grant.is_on_every_model() {
            if matches!(grant.scope, GrantScope::Related { .. })
                || grant.restricting_domain().is_some()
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
        if let GrantScope::Related { field } = &grant.scope {
            GrantCompiler::related_target(schema, grant, field)?;
        }
        GrantCompiler::domain(environment, schema, grant, subject)
            .await
            .map_err(|error| invalid(error.to_string()))?;
        Ok(())
    }

    async fn validate_field_access(environment: &mut Environment) -> Result<(), SecurityError> {
        let [
            model_column,
            field_column,
            level_column,
            active_column,
            write_date_column,
        ] = SqlIdentifier::quote_all([
            FieldPermission::FIELD_MODEL,
            FieldPermission::FIELD_FIELD,
            FieldPermission::FIELD_LEVEL,
            FieldPermission::FIELD_ACTIVE,
            ModelSchema::WRITE_DATE,
        ])?;
        let rows = environment
            .fetch_all(SqlStatement::new(
                format!(
                    "SELECT {model_column}, {field_column}, {level_column} FROM {} WHERE {active_column} AND {write_date_column} = now()",
                    SqlIdentifier::quote(FieldPermission::TABLE)?
                ),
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
