#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OdooPermissionSource {
    ModelAccess,
    RecordRule,
    Access,
}

impl OdooPermissionSource {
    pub fn model(self) -> &'static str {
        match self {
            Self::ModelAccess => "ir.model.access",
            Self::RecordRule => "ir.rule",
            Self::Access => "ir.access",
        }
    }

    pub(crate) fn from_model(model: &str) -> Option<Self> {
        [Self::ModelAccess, Self::RecordRule, Self::Access]
            .into_iter()
            .find(|source| source.model() == model)
    }
}
