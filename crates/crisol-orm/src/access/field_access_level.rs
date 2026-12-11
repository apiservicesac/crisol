#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FieldAccessLevel {
    Hidden,
    ReadOnly,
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
