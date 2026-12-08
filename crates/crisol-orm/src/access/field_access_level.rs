/// What a user may do with one field of a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FieldAccessLevel {
    /// Left out of reads, views, exports and searches; never written.
    Hidden,
    /// Read, but writes are refused.
    ReadOnly,
    /// Read and written as the field itself allows.
    Editable,
}

impl FieldAccessLevel {
    pub fn code(self) -> &'static str {
        match self {
            Self::Hidden => "hidden",
            Self::ReadOnly => "readonly",
            Self::Editable => "editable",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "hidden" => Some(Self::Hidden),
            "readonly" => Some(Self::ReadOnly),
            "editable" => Some(Self::Editable),
            _ => None,
        }
    }
}
