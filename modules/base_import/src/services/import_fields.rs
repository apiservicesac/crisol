use crisol_core::{FieldDefinition, FieldKind};
use crisol_orm::ModelSchema;

pub struct ImportFields;

impl ImportFields {
    pub fn importable(schema: &ModelSchema) -> Vec<&FieldDefinition> {
        schema
            .fields()
            .iter()
            .filter(|field| Self::is_importable(field))
            .collect()
    }

    fn is_importable(field: &FieldDefinition) -> bool {
        let writable = field.computation.is_none() && field.related.is_none();
        let kind = matches!(
            field.kind,
            FieldKind::Char
                | FieldKind::Text
                | FieldKind::Html
                | FieldKind::Boolean
                | FieldKind::Integer
                | FieldKind::Float
                | FieldKind::Monetary
                | FieldKind::Date
                | FieldKind::DateTime
                | FieldKind::Selection(_)
                | FieldKind::Many2one { .. }
                | FieldKind::Many2many { .. }
        );
        writable && kind && !ModelSchema::is_magic(&field.name)
    }

    pub fn matched(schema: &ModelSchema, header: &str) -> Option<String> {
        let wanted = header.trim().to_lowercase();
        let wanted = wanted.strip_suffix("/id").unwrap_or(&wanted);
        Self::importable(schema)
            .into_iter()
            .find(|field| {
                field.name.to_lowercase() == wanted || field.string.to_lowercase() == wanted
            })
            .map(|field| field.name.clone())
    }
}
