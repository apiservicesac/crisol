use crate::CrisolError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NullsPosition {
    First,
    Last,
}

impl NullsPosition {
    pub fn parse(text: &str) -> Result<Self, CrisolError> {
        match text.to_ascii_lowercase().as_str() {
            "first" => Ok(Self::First),
            "last" => Ok(Self::Last),
            other => Err(CrisolError::InvalidOrder(format!(
                "`{other}` is not a position for empty values"
            ))),
        }
    }

    pub fn keyword(self) -> &'static str {
        match self {
            Self::First => "nulls first",
            Self::Last => "nulls last",
        }
    }
}
