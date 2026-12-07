use std::collections::{BTreeMap, BTreeSet, HashMap};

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

    /// For each `(previous, current)` pair of a record, the rows of the
    /// tracked fields whose value changed. The field ids and the names of
    /// the many2one values are read once for all the records.
    pub async fn changes_many(
        environment: &mut Environment,
        schema: &ModelSchema,
        records: &[(&FieldValues, &FieldValues)],
    ) -> Result<Vec<Vec<FieldValues>>, OrmError> {
        let tracked = Self::tracked_fields(schema);
        let changed: Vec<Vec<&FieldDefinition>> = records
            .iter()
            .map(|(previous, current)| {
                tracked
                    .iter()
                    .copied()
                    .filter(|field| previous.contains(&field.name))
                    .filter(|field| {
                        let old = previous.get(&field.name).unwrap_or(&Value::Null);
                        let new = current.get(&field.name).unwrap_or(&Value::Null);
                        Self::normalized(old) != Self::normalized(new)
                    })
                    .collect()
            })
            .collect();
        let mut fields: Vec<&FieldDefinition> = Vec::new();
        for field in changed.iter().flatten() {
            if !fields.iter().any(|known| known.name == field.name) {
                fields.push(field);
            }
        }
        if fields.is_empty() {
            return Ok(vec![Vec::new(); records.len()]);
        }
        let field_ids = Self::field_ids(environment, &schema.name, &fields).await?;
        let names = Self::many2one_names(environment, records, &changed).await?;
        Ok(records
            .iter()
            .zip(&changed)
            .map(|((previous, current), fields)| {
                fields
                    .iter()
                    .map(|field| {
                        let mut row = FieldValues::new();
                        if let Some(field_id) = field_ids.get(&field.name) {
                            row.insert("field_id", Value::Integer(*field_id));
                        }
                        let old = previous.get(&field.name).unwrap_or(&Value::Null);
                        let new = current.get(&field.name).unwrap_or(&Value::Null);
                        Self::store(field, "old", old, &names, &mut row);
                        Self::store(field, "new", new, &names, &mut row);
                        row
                    })
                    .collect()
            })
            .collect())
    }

    /// The display names of the many2one values that changed, by comodel
    /// and id: one read per comodel.
    async fn many2one_names(
        environment: &mut Environment,
        records: &[(&FieldValues, &FieldValues)],
        changed: &[Vec<&FieldDefinition>],
    ) -> Result<HashMap<(String, i64), String>, OrmError> {
        let mut wanted: BTreeMap<&str, BTreeSet<i64>> = BTreeMap::new();
        for ((previous, current), fields) in records.iter().zip(changed) {
            for field in fields {
                if let FieldKind::Many2one { comodel, .. } = &field.kind {
                    let ids = wanted.entry(comodel.as_str()).or_default();
                    for values in [previous, current] {
                        if let Some(id) = values.get(&field.name).and_then(Value::as_integer) {
                            ids.insert(id);
                        }
                    }
                }
            }
        }
        let mut names = HashMap::new();
        for (comodel, ids) in wanted {
            let ids: Vec<i64> = ids.into_iter().collect();
            for (id, name) in environment.display_names(comodel, &ids).await? {
                names.insert((comodel.to_owned(), id), name);
            }
        }
        Ok(names)
    }

    /// Empty texts and false read alike.
    fn normalized(value: &Value) -> &Value {
        match value {
            Value::Text(text) if text.is_empty() => &Value::Null,
            Value::Boolean(false) => &Value::Null,
            other => other,
        }
    }

    fn store(
        field: &FieldDefinition,
        side: &str,
        value: &Value,
        names: &HashMap<(String, i64), String>,
        row: &mut FieldValues,
    ) {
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
                let name = names
                    .get(&(comodel.clone(), *id))
                    .cloned()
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
    }

    async fn field_ids(
        environment: &mut Environment,
        model: &str,
        fields: &[&FieldDefinition],
    ) -> Result<HashMap<String, i64>, OrmError> {
        let names: Vec<&str> = fields.iter().map(|field| field.name.as_str()).collect();
        let domain = DomainParser::parse(&json!([["model", "=", model], ["name", "in", names]]))?;
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::FIELD_MODEL,
                        &domain,
                        &["id", "name"],
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await;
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
