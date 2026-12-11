use crisol_core::{FieldDefinition, FieldKind};

/// PostgreSQL column type of a field.
pub(crate) struct ColumnType;

impl ColumnType {
    /// The column of a field: translatable fields keep `jsonb` by language.
    pub(crate) fn of_field(field: &FieldDefinition) -> Option<&'static str> {
        if field.translation.is_translated() {
            return Some("jsonb");
        }
        Self::of(&field.kind)
    }

    pub(crate) fn of(kind: &FieldKind) -> Option<&'static str> {
        Some(match kind {
            FieldKind::Char | FieldKind::Selection(_) => "character varying",
            FieldKind::Text | FieldKind::Html => "text",
            FieldKind::Boolean => "boolean",
            FieldKind::Integer | FieldKind::Many2one { .. } => "bigint",
            FieldKind::Float => "double precision",
            FieldKind::Monetary => "numeric",
            FieldKind::Date => "date",
            FieldKind::DateTime => "timestamp with time zone",
            FieldKind::Json | FieldKind::Properties => "jsonb",
            FieldKind::One2many { .. }
            | FieldKind::Many2many { .. }
            | FieldKind::Binary
            | FieldKind::Image { .. } => return None,
        })
    }
}
