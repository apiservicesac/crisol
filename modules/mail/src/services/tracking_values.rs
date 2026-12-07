use chrono::{NaiveTime, TimeZone, Utc};
use crisol_core::{DomainParser, FieldDefinition, FieldKind, FieldValues, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, SearchOptions};
use serde_json::json;

/// The `mail.tracking.value` rows of a change (Odoo's `_track_finalize` and
/// `_create_tracking_values`): one per tracked field whose value changed,
/// in tracking order, each value stored in the column of its kind.
pub struct TrackingValues;

impl TrackingValues {
    pub const FIELD_MODEL: &'static str = "ir.model.fields";

    /// The tracked fields of a model, in tracking order.
    pub fn tracked_fields(schema: &ModelSchema) -> Vec<&FieldDefinition> {
        let mut fields: Vec<&FieldDefinition> = schema
            .fields()
            .iter()
            .filter(|field| {
                field.tracking.is_some() && !field.is_delegated() && !field.is_confidential()
            })
            .collect();
        fields.sort_by_key(|field| field.tracking);
        fields
    }

    /// The rows for the tracked fields whose value went from `previous` to
    /// `current`.
    pub async fn changes(
        environment: &mut Environment,
        schema: &ModelSchema,
        previous: &FieldValues,
        current: &FieldValues,
    ) -> Result<Vec<FieldValues>, OrmError> {
        let changed: Vec<&FieldDefinition> = Self::tracked_fields(schema)
            .into_iter()
            .filter(|field| previous.contains(&field.name))
            .filter(|field| {
                let old = previous.get(&field.name).unwrap_or(&Value::Null);
                let new = current.get(&field.name).unwrap_or(&Value::Null);
                Self::normalized(old) != Self::normalized(new)
            })
            .collect();
        if changed.is_empty() {
            return Ok(Vec::new());
        }
        let field_ids = Self::field_ids(environment, &schema.name, &changed).await?;
        let mut rows = Vec::with_capacity(changed.len());
        for field in changed {
            let mut row = FieldValues::new();
            if let Some(field_id) = field_ids.iter().find(|(name, _)| name == &field.name) {
                row.insert("field_id", Value::Integer(field_id.1));
            }
            let old = previous.get(&field.name).unwrap_or(&Value::Null);
            let new = current.get(&field.name).unwrap_or(&Value::Null);
            Self::store(environment, field, "old", old, &mut row).await?;
            Self::store(environment, field, "new", new, &mut row).await?;
            rows.push(row);
        }
        Ok(rows)
    }

    /// Empty texts and false read alike.
    fn normalized(value: &Value) -> &Value {
        match value {
            Value::Text(text) if text.is_empty() => &Value::Null,
            Value::Boolean(false) => &Value::Null,
            other => other,
        }
    }

    async fn store(
        environment: &mut Environment,
        field: &FieldDefinition,
        side: &str,
        value: &Value,
        row: &mut FieldValues,
    ) -> Result<(), OrmError> {
        let column = |kind: &str| format!("{side}_value_{kind}");
        match (&field.kind, value) {
            (_, Value::Null) => {}
            (FieldKind::Boolean, Value::Boolean(flag)) => {
                row.insert(&column("integer"), Value::Integer(i64::from(*flag)));
            }
            (FieldKind::Integer, Value::Integer(number)) => {
                row.insert(&column("integer"), Value::Integer(*number));
            }
            (FieldKind::Float, Value::Float(number)) => {
                row.insert(&column("float"), Value::Float(*number));
            }
            (FieldKind::Monetary, Value::Decimal(amount)) => {
                row.insert(
                    &column("float"),
                    Value::Float(amount.to_string().parse().unwrap_or_default()),
                );
            }
            (FieldKind::Date, Value::Date(date)) => {
                let midnight = Utc.from_utc_datetime(&date.and_time(NaiveTime::MIN));
                row.insert(&column("datetime"), Value::DateTime(midnight));
            }
            (FieldKind::DateTime, Value::DateTime(moment)) => {
                row.insert(&column("datetime"), Value::DateTime(*moment));
            }
            (FieldKind::Selection(options), Value::Text(key)) => {
                let label = options
                    .iter()
                    .find(|option| &option.value == key)
                    .map_or(key.as_str(), |option| option.label.as_str());
                row.insert(&column("char"), Value::Text(label.to_owned()));
            }
            (FieldKind::Many2one { comodel, .. }, Value::Integer(id)) => {
                let name = environment
                    .display_names(comodel, &[*id])
                    .await?
                    .remove(id)
                    .unwrap_or_default();
                row.insert(&column("integer"), Value::Integer(*id));
                row.insert(&column("char"), Value::Text(name));
            }
            (FieldKind::Text | FieldKind::Html, Value::Text(text)) => {
                row.insert(&column("text"), Value::Text(text.clone()));
            }
            (_, other) => {
                let text = match other {
                    Value::Text(text) => text.clone(),
                    other => other.to_json().to_string(),
                };
                row.insert(&column("char"), Value::Text(text));
            }
        }
        Ok(())
    }

    async fn field_ids(
        environment: &mut Environment,
        model: &str,
        fields: &[&FieldDefinition],
    ) -> Result<Vec<(String, i64)>, OrmError> {
        let names: Vec<&str> = fields.iter().map(|field| field.name.as_str()).collect();
        let domain = DomainParser::parse(&json!([["model", "=", model], ["name", "in", names]]))?;
        environment.enter_sudo();
        let rows = environment
            .search_read(
                Self::FIELD_MODEL,
                &domain,
                &["id", "name"],
                &SearchOptions::new(),
            )
            .await;
        environment.leave_sudo();
        Ok(rows?
            .iter()
            .filter_map(|row| {
                Some((
                    row.get("name").and_then(Value::as_text)?.to_owned(),
                    row.get("id").and_then(Value::as_integer)?,
                ))
            })
            .collect())
    }
}
