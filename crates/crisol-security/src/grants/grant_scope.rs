use crate::{GrantScopeKind, SecurityError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrantScope {
    All,
    Company,
    Own,
    Related { field: String },
}

impl GrantScope {
    pub fn parse(code: &str, related_field: Option<String>) -> Result<Self, SecurityError> {
        let invalid = |reason: String| SecurityError::InvalidPermission(reason);
        let kind = GrantScopeKind::parse(code)
            .ok_or_else(|| invalid(format!("unknown scope `{code}`")))?;
        Ok(match kind {
            GrantScopeKind::All => Self::All,
            GrantScopeKind::Company => Self::Company,
            GrantScopeKind::Own => Self::Own,
            GrantScopeKind::Related => Self::Related {
                field: related_field
                    .filter(|field| !field.is_empty())
                    .ok_or_else(|| invalid("the related scope needs a related field".to_owned()))?,
            },
        })
    }

    pub fn kind(&self) -> GrantScopeKind {
        match self {
            Self::All => GrantScopeKind::All,
            Self::Company => GrantScopeKind::Company,
            Self::Own => GrantScopeKind::Own,
            Self::Related { .. } => GrantScopeKind::Related,
        }
    }
}
