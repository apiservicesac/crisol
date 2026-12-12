use serde::{Serialize, Serializer};

use crate::SecurityError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrantScope {
    All,
    Company,
    Own,
    Related { field: String },
}

impl GrantScope {
    pub fn code(&self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Company => "company",
            Self::Own => "own",
            Self::Related { .. } => "related",
        }
    }

    pub fn parse(code: &str, related_field: Option<String>) -> Result<Self, SecurityError> {
        let invalid = |reason: String| Err(SecurityError::InvalidPermission(reason));
        match code {
            "all" => Ok(Self::All),
            "company" => Ok(Self::Company),
            "own" => Ok(Self::Own),
            "related" => match related_field.filter(|field| !field.is_empty()) {
                Some(field) => Ok(Self::Related { field }),
                None => invalid("the related scope needs a related field".to_owned()),
            },
            _ => invalid(format!("unknown scope `{code}`")),
        }
    }
}

impl Serialize for GrantScope {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}
