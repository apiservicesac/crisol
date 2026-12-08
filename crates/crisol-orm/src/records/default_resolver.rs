use chrono::{NaiveDate, Utc};
use crisol_core::{
    CrisolError, DynamicDefault, FieldDefault, FieldDefinition, FieldKind, FieldValues, Value,
};

use sqlx::Row;

use crate::sql::{SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError};

/// The defaults of one create call, resolved once for every row: values of
/// the defaults providers (`ir.default`, many2many lists included), then dynamic defaults taken from the
/// environment (today in the user's timezone, UTC without one, the user's
/// language and timezone), then the
/// fields' constant defaults.
pub(crate) struct DefaultResolver {
    provided: FieldValues,
    user: Value,
    company: Value,
    today: Value,
    now: Value,
    language: Value,
    timezone: Value,
}

impl DefaultResolver {
    pub(crate) async fn prepare(
        environment: &mut Environment,
        model: &str,
    ) -> Result<Self, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut provided = FieldValues::new();
        for provider in registry.defaults_providers() {
            let values = provider.defaults(environment, model).await?;
            for (field_name, value) in values.iter() {
                let field = schema.field(field_name)?;
                let links = matches!(field.kind, FieldKind::Many2many { .. });
                if !field.has_column() && !links {
                    return Err(CrisolError::Validation(format!(
                        "stored defaults cannot set `{model}.{field_name}`, it has no column"
                    ))
                    .into());
                }
                provided.insert(field_name, value.clone());
            }
        }
        let now = Utc::now();
        let needs_today = schema
            .column_fields()
            .any(|field| field.default == Some(FieldDefault::Dynamic(DynamicDefault::Today)));
        let today = match (
            needs_today,
            environment.context().timezone().map(str::to_owned),
        ) {
            (true, Some(timezone)) => Self::today_in(environment, &timezone).await?,
            _ => now.date_naive(),
        };
        Ok(Self {
            provided,
            user: environment
                .context()
                .user_id()
                .map_or(Value::Null, Value::Integer),
            company: environment
                .context()
                .company_id()
                .map_or(Value::Null, Value::Integer),
            today: Value::Date(today),
            now: Value::DateTime(now),
            language: Value::from(environment.context().language()),
            timezone: environment
                .context()
                .timezone()
                .map_or(Value::Null, Value::from),
        })
    }

    /// Today's date in the user's timezone, from PostgreSQL's timezone database.
    async fn today_in(
        environment: &mut Environment,
        timezone: &str,
    ) -> Result<NaiveDate, OrmError> {
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_text(timezone);
        let rows = environment
            .fetch_all(SqlStatement::new(
                format!("SELECT (now() AT TIME ZONE {placeholder})::date"),
                parameters,
            ))
            .await?;
        let row = rows.first().ok_or_else(|| {
            OrmError::Binding("the current date query returned no row".to_owned())
        })?;
        Ok(row.try_get::<NaiveDate, _>(0)?)
    }

    /// Fills the many2many fields the caller left out with the provided
    /// defaults, before the links are split from the row.
    pub(crate) fn apply_links(&self, schema: &ModelSchema, row: &mut FieldValues) {
        for (field_name, value) in self.provided.iter() {
            let links = schema
                .field(field_name)
                .is_ok_and(|field| matches!(field.kind, FieldKind::Many2many { .. }));
            if links && !row.contains(field_name) {
                row.insert(field_name, value.clone());
            }
        }
    }

    /// Fills every column of the row that the caller left out and has a default.
    pub(crate) fn apply(&self, schema: &ModelSchema, row: &mut FieldValues) {
        for (field_name, value) in self.provided.iter() {
            let column = schema
                .field(field_name)
                .is_ok_and(FieldDefinition::has_column);
            if column && !row.contains(field_name) {
                row.insert(field_name, value.clone());
            }
        }
        for field in schema.column_fields() {
            if row.contains(&field.name) {
                continue;
            }
            if let Some(value) = self.default_of(field) {
                row.insert(&field.name, value);
            }
        }
    }

    fn default_of(&self, field: &FieldDefinition) -> Option<Value> {
        let default = match field.default.as_ref()? {
            FieldDefault::Value(value) => return Some(value.clone()),
            FieldDefault::Dynamic(default) => default,
        };
        Some(match default {
            DynamicDefault::CurrentUser => self.user.clone(),
            DynamicDefault::CurrentCompany => self.company.clone(),
            DynamicDefault::Today => self.today.clone(),
            DynamicDefault::Now => self.now.clone(),
            DynamicDefault::Language => self.language.clone(),
            DynamicDefault::Timezone => self.timezone.clone(),
        })
    }
}
