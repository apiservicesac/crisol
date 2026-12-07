/// Which Odoo model a permission comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OdooPermissionSource {
    /// `ir.model.access` (Odoo 19 and before): operations of a group.
    ModelAccess,
    /// `ir.rule`: a domain, global (restriction) or for some groups.
    RecordRule,
    /// `ir.access` (Odoo 20): a grant with a group, a restriction without.
    Access,
}

impl OdooPermissionSource {
    pub fn model(self) -> &'static str {
        match self {
            OdooPermissionSource::ModelAccess => "ir.model.access",
            OdooPermissionSource::RecordRule => "ir.rule",
            OdooPermissionSource::Access => "ir.access",
        }
    }

    pub fn from_model(model: &str) -> Option<Self> {
        [Self::ModelAccess, Self::RecordRule, Self::Access]
            .into_iter()
            .find(|source| source.model() == model)
    }
}
