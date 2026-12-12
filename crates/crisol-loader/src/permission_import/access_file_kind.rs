use crisol_security::GrantOrigin;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessFileKind {
    ModelAccess,
    RecordRule,
    Access,
}

impl AccessFileKind {
    pub fn model(self) -> &'static str {
        match self {
            Self::ModelAccess => "ir.model.access",
            Self::RecordRule => "ir.rule",
            Self::Access => "ir.access",
        }
    }

    pub fn imported_from(self) -> GrantOrigin {
        match self {
            Self::ModelAccess => GrantOrigin::ModelAccess,
            Self::RecordRule => GrantOrigin::RecordRule,
            Self::Access => GrantOrigin::Access,
        }
    }

    pub(crate) fn from_model(model: &str) -> Option<Self> {
        [Self::ModelAccess, Self::RecordRule, Self::Access]
            .into_iter()
            .find(|source| source.model() == model)
    }
}
