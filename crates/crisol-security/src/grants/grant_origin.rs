use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum GrantOrigin {
    #[selection(label = "Model access row")]
    ModelAccess,
    #[selection(label = "Record rule")]
    RecordRule,
    #[selection(label = "Access row")]
    Access,
}
