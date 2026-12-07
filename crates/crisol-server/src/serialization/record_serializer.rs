use std::collections::{BTreeMap, HashMap};

use crisol_core::{FieldKind, FieldValues, Value};
use crisol_orm::{Environment, ModelSchema};
use serde_json::{Map, Value as Json};

use super::DisplayNames;
use crate::ApiError;

/// Turns records into API JSON: many2one as `[id, "name"]`, empty values as
/// `false`, sensitive fields dropped.
pub(crate) struct RecordSerializer;

impl RecordSerializer {
    pub(crate) async fn serialize(
        environment: &mut Environment,
        schema: &ModelSchema,
        records: &[FieldValues],
    ) -> Result<Vec<Json>, ApiError> {
        let mut names: BTreeMap<String, HashMap<i64, String>> = BTreeMap::new();
        for field in schema.fields() {
            let FieldKind::Many2one { comodel, .. } = &field.kind else {
                continue;
            };
            let ids: Vec<i64> = records
                .iter()
                .filter_map(|record| record.get(&field.name).and_then(Value::as_integer))
                .collect();
            if !ids.is_empty() {
                let resolved = DisplayNames::resolve(environment, comodel, &ids).await?;
                names.entry(comodel.clone()).or_default().extend(resolved);
            }
        }
        Ok(records
            .iter()
            .map(|record| Self::record(schema, record, &names))
            .collect())
    }

    fn record(
        schema: &ModelSchema,
        record: &FieldValues,
        names: &BTreeMap<String, HashMap<i64, String>>,
    ) -> Json {
        let mut object = Map::new();
        for (field_name, value) in record.iter() {
            let Ok(field) = schema.field(field_name) else {
                continue;
            };
            if field.is_confidential() {
                continue;
            }
            let json = match (&field.kind, value) {
                (FieldKind::Many2one { comodel, .. }, Value::Integer(id)) => {
                    let name = names
                        .get(comodel)
                        .and_then(|known| known.get(id))
                        .cloned()
                        .unwrap_or_else(|| format!("#{id}"));
                    Json::Array(vec![Json::from(*id), Json::String(name)])
                }
                _ => value.to_json(),
            };
            object.insert(field_name.to_owned(), json);
        }
        Json::Object(object)
    }
}
