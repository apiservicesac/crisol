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

    pub fn imported_from(self) -> &'static str {
        match self {
            Self::ModelAccess => "model_access",
            Self::RecordRule => "record_rule",
            Self::Access => "access",
        }
    }

    pub(crate) fn from_model(model: &str) -> Option<Self> {
        [Self::ModelAccess, Self::RecordRule, Self::Access]
            .into_iter()
            .find(|source| source.model() == model)
    }
}
