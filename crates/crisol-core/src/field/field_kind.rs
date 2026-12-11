use super::{OnDelete, SelectionOption};

#[derive(Debug, Clone, PartialEq)]
pub enum FieldKind {
    Char,
    Text,
    Boolean,
    Integer,
    Float,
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
    Html,
    Binary,
    Image {
        max_bytes: u64,
        max_width: u32,
        max_height: u32,
    },
    Properties,
}

impl FieldKind {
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

    pub fn is_binary(&self) -> bool {
        matches!(self, Self::Binary | Self::Image { .. })
    }

    pub fn is_textual(&self) -> bool {
        matches!(
            self,
            Self::Char | Self::Text | Self::Html | Self::Selection(_)
        )
    }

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
