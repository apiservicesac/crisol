use super::{OnDelete, SelectionOption};

/// The type of a field and, for relations, what it points to.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldKind {
    Char,
    Text,
    Boolean,
    Integer,
    Float,
    /// Exact decimal for money and quantities, stored as `numeric`.
    Monetary,
    Date,
    DateTime,
    Selection(Vec<SelectionOption>),
    Many2one {
        comodel: String,
        on_delete: OnDelete,
    },
    One2many {
        comodel: String,
        inverse: String,
    },
    Many2many {
        comodel: String,
        relation: String,
        column: String,
        comodel_column: String,
    },
    Json,
    /// Rich text, stored as `text` and sanitized against an allow-list on write.
    Html,
    /// File content kept in the attachment store and linked to the record
    /// by an `ir.attachment` row (`res_field`), as in Odoo: no column.
    Binary,
    /// A binary that must be an image no larger than `max_bytes`, scaled down
    /// to fit `max_width` × `max_height` pixels when written (0: no limit).
    Image {
        max_bytes: u64,
        max_width: u32,
        max_height: u32,
    },
    /// A JSON object of free-form properties (`jsonb`), e.g. Odoo's property fields.
    Properties,
}

impl FieldKind {
    /// Whether the field owns a column in the model's table: relations to
    /// many records live in other tables and binary content in `ir.attachment`.
    pub fn has_column(&self) -> bool {
        !matches!(
            self,
            Self::One2many { .. } | Self::Many2many { .. } | Self::Binary | Self::Image { .. }
        )
    }

    pub fn comodel(&self) -> Option<&str> {
        match self {
            Self::Many2one { comodel, .. }
            | Self::One2many { comodel, .. }
            | Self::Many2many { comodel, .. } => Some(comodel),
            _ => None,
        }
    }

    pub fn is_relational(&self) -> bool {
        self.comodel().is_some()
    }

    /// Whether values are references to content in the attachment store.
    pub fn is_binary(&self) -> bool {
        matches!(self, Self::Binary | Self::Image { .. })
    }

    pub fn is_textual(&self) -> bool {
        matches!(
            self,
            Self::Char | Self::Text | Self::Html | Self::Selection(_)
        )
    }

    /// Short type name, as written in XML data files and shown by `crisol inspect`.
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Char => "char",
            Self::Text => "text",
            Self::Boolean => "boolean",
            Self::Integer => "integer",
            Self::Float => "float",
            Self::Monetary => "monetary",
            Self::Date => "date",
            Self::DateTime => "datetime",
            Self::Selection(_) => "selection",
            Self::Many2one { .. } => "many2one",
            Self::One2many { .. } => "one2many",
            Self::Many2many { .. } => "many2many",
            Self::Json => "json",
            Self::Html => "html",
            Self::Binary => "binary",
            Self::Image { .. } => "image",
            Self::Properties => "properties",
        }
    }
}
