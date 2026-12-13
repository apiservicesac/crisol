use std::collections::HashSet;

use crisol_core::{BoxFuture, CrisolError, Domain, FieldKind, FieldValues, Value};
use crisol_loader::ReflectedField;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{DefaultsProvider, Environment, OrmError, SearchOptions};
use serde_json::{Value as Json, json};
use sqlx::Row;

use crate::models::DefaultValue;

pub struct DefaultValues;

impl DefaultValues {
    pub async fn set(
        environment: &mut Environment,
        model: &str,
        field_name: &str,
        value: &Json,
        user_id: Option<i64>,
        company_id: Option<i64>,
    ) -> Result<(), OrmError> {
        let registry = environment.registry().clone();
        let invalid_field =
            || CrisolError::Validation(format!("Invalid field {model}.{field_name}"));
        let field = registry
            .model(model)
            .and_then(|schema| schema.field(field_name).cloned())
            .map_err(|_| invalid_field())?;
        Value::from_json(&field.kind, value).map_err(|_| {
            CrisolError::Validation(format!("Invalid value for {model}.{field_name}: {value}"))
        })?;

        environment
            .as_superuser(async |environment| {
                Self::save(environment, model, field_name, value, user_id, company_id).await
            })
            .await
    }

    pub async fn get(
        environment: &mut Environment,
        model: &str,
        field_name: &str,
        user_id: Option<i64>,
        company_id: Option<i64>,
    ) -> Result<Option<Json>, OrmError> {
        let found = environment
            .as_superuser(async |environment| {
                Self::find(environment, model, field_name, user_id, company_id).await
            })
            .await;
        Ok(found?.and_then(|(_, json_value)| serde_json::from_str(&json_value).ok()))
    }

    async fn save(
        environment: &mut Environment,
        model: &str,
        field_name: &str,
        value: &Json,
        user_id: Option<i64>,
        company_id: Option<i64>,
    ) -> Result<(), OrmError> {
        let json_value = value.to_string();
        match Self::find(environment, model, field_name, user_id, company_id).await? {
            Some((_, current)) if current == json_value => Ok(()),
            Some((id, _)) => {
                environment
                    .browse(DefaultValue::NAME, vec![id])
                    .write(
                        environment,
                        FieldValues::new().with("json_value", json_value),
                    )
                    .await
            }
            None => {
                let field_id = Self::field_id(environment, model, field_name).await?;
                let values = FieldValues::new()
                    .with("field_id", field_id)
                    .with("user_id", user_id.map_or(Value::Null, Value::Integer))
                    .with("company_id", company_id.map_or(Value::Null, Value::Integer))
                    .with("json_value", json_value);
                environment.create(DefaultValue::NAME, vec![values]).await?;
                Ok(())
            }
        }
    }

    async fn find(
        environment: &mut Environment,
        model: &str,
        field_name: &str,
        user_id: Option<i64>,
        company_id: Option<i64>,
    ) -> Result<Option<(i64, String)>, OrmError> {
        let field_id = Self::field_id(environment, model, field_name).await?;
        let domain = Domain::equal("field_id", json!(field_id))
            .and(Domain::equal(
                "user_id",
                user_id.map_or(json!(false), |id| json!(id)),
            ))
            .and(Domain::equal(
                "company_id",
                company_id.map_or(json!(false), |id| json!(id)),
            ))
            .and(Domain::equal("condition", json!(false)));
        let rows = environment
            .search_read(
                DefaultValue::NAME,
                &domain,
                &["json_value"],
                &SearchOptions::new().limit(1),
            )
            .await?;
        Ok(rows.first().and_then(|row| {
            Some((
                row.get("id").and_then(Value::as_integer)?,
                row.get("json_value").and_then(Value::as_text)?.to_owned(),
            ))
        }))
    }

    async fn field_id(
        environment: &mut Environment,
        model: &str,
        field_name: &str,
    ) -> Result<i64, OrmError> {
        let domain =
            Domain::equal("model", json!(model)).and(Domain::equal("name", json!(field_name)));
        let found = environment
            .search(
                ReflectedField::NAME,
                &domain,
                &SearchOptions::new().limit(1),
            )
            .await?;
        found.ids().first().copied().ok_or_else(|| {
            CrisolError::Validation(format!("Invalid field {model}.{field_name}")).into()
        })
    }

    async fn applicable(
        environment: &mut Environment,
        model: &str,
    ) -> Result<FieldValues, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut parameters = SqlParameters::new();
        let model_placeholder = parameters.push_text(model);
        let user = parameters.push_value(
            &FieldKind::Integer,
            &environment
                .context()
                .user_id()
                .map_or(Value::Null, Value::Integer),
        )?;
        let company = parameters.push_value(
            &FieldKind::Integer,
            &environment
                .context()
                .company_id()
                .map_or(Value::Null, Value::Integer),
        )?;
        let sql = format!(
            "SELECT field.\"name\", stored.\"json_value\" FROM {defaults} stored \
             JOIN {fields} field ON stored.\"field_id\" = field.\"id\" \
             WHERE field.\"model\" = {model_placeholder} \
             AND (stored.\"user_id\" IS NULL OR stored.\"user_id\" = {user}) \
             AND (stored.\"company_id\" IS NULL OR stored.\"company_id\" = {company}) \
             AND stored.\"condition\" IS NULL \
             ORDER BY stored.\"user_id\", stored.\"company_id\", stored.\"id\"",
            defaults = SqlIdentifier::quote(registry.model(DefaultValue::NAME)?.table())?,
            fields = SqlIdentifier::quote(registry.model(ReflectedField::NAME)?.table())?,
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut seen = HashSet::new();
        let mut values = FieldValues::new();
        for row in rows {
            let field_name: String = row.try_get(0)?;
            let json_value: String = row.try_get(1)?;
            if !seen.insert(field_name.clone()) {
                continue;
            }
            let Ok(field) = schema.field(&field_name) else {
                continue;
            };
            let Ok(json) = serde_json::from_str::<Json>(&json_value) else {
                continue;
            };
            let settable = field.has_column() || matches!(field.kind, FieldKind::Many2many { .. });
            if let (true, Ok(value)) = (settable, Value::from_json(&field.kind, &json)) {
                values.insert(&field_name, value);
            }
        }
        Ok(values)
    }
}

impl DefaultsProvider for DefaultValues {
    fn defaults<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<FieldValues, OrmError>> {
        Box::pin(Self::applicable(environment, model))
    }
}
