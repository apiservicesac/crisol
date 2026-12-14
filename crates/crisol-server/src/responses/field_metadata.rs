use std::collections::HashMap;

use crisol_core::{FieldComputation, FieldDefinition, FieldKind, FieldPath, SelectionOption};
use crisol_orm::{FieldAccess, FieldAccessLevel, ModelSchema};
use serde_json::{Map, Value as Json, json};

use super::FieldLabels;

pub(crate) struct FieldMetadata;

impl FieldMetadata {
    pub(crate) fn describe(
        schema: &ModelSchema,
        labels: &FieldLabels,
        dynamic: &HashMap<String, Vec<SelectionOption>>,
        digits: &HashMap<String, (u32, u32)>,
        field_access: Option<&FieldAccess>,
    ) -> Json {
        let mut fields = Map::new();
        for field in schema
            .fields()
            .iter()
            .filter(|field| !field.confidentiality.is_sensitive())
        {
            let level = field_access.map_or(FieldAccessLevel::Editable, |access| {
                access.level(&field.name)
            });
            if level == FieldAccessLevel::Hidden {
                continue;
            }
            let mut description = Self::field(field, labels, dynamic.get(&field.name), level);
            if let Some(object) = description.as_object_mut() {
                if schema.triggers_onchange(&field.name) {
                    object.insert("onchange".into(), Json::Bool(true));
                }
                if let Some((precision, scale)) = digits.get(&field.name) {
                    object.insert("digits".into(), json!([precision, scale]));
                }
                if let Some(currency_field) = &field.currency_field {
                    object.insert("currency_field".into(), json!(currency_field));
                }
                if schema.rec_name() == Some(field.name.as_str()) {
                    object.insert("rec_name".into(), Json::Bool(true));
                }
            }
            fields.insert(field.name.clone(), description);
        }
        Json::Object(fields)
    }

    fn field(
        field: &FieldDefinition,
        labels: &FieldLabels,
        dynamic: Option<&Vec<SelectionOption>>,
        level: FieldAccessLevel,
    ) -> Json {
        let mut description = json!({
            "type": field.kind.type_name(),
            "string": labels.string(field),
            "help": labels.help(field),
            "required": field.required,
            "readonly": field.readonly
                || ModelSchema::is_magic(&field.name)
                || level == FieldAccessLevel::ReadOnly
                || !field.accepts_writes(),
        });
        if let (Some(FieldComputation::SameRecord { depends, .. }), Some(object)) =
            (&field.computation, description.as_object_mut())
        {
            let depends: Vec<&str> = depends.iter().map(FieldPath::as_str).collect();
            object.insert("depends".into(), json!(depends));
            object.insert("store".into(), Json::Bool(field.has_column()));
        }
        let object = description.as_object_mut();
        match (&field.kind, object) {
            (FieldKind::Selection(options), Some(object)) => {
                let options: Vec<Json> = match dynamic {
                    Some(dynamic) => dynamic
                        .iter()
                        .map(|option| json!([option.value, option.label]))
                        .collect(),
                    None => options
                        .iter()
                        .map(|option| {
                            json!([
                                option.value,
                                labels.option(field, &option.value, &option.label)
                            ])
                        })
                        .collect(),
                };
                object.insert("selection".into(), Json::Array(options));
            }
            (kind, Some(object)) => {
                if let Some(comodel) = kind.comodel() {
                    object.insert("relation".into(), Json::String(comodel.to_owned()));
                }
                if let FieldKind::One2many { inverse, .. } = kind {
                    object.insert("relation_field".into(), Json::String(inverse.clone()));
                }
            }
            _ => {}
        }
        description
    }
}
