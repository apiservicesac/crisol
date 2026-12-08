use crate::MethodDefinition;

/// A method a module declares on a model (`#[methods]`), before the
/// registry chains it.
pub(crate) struct MethodRegistration {
    pub(crate) module: String,
    pub(crate) model: String,
    pub(crate) method: String,
    pub(crate) definition: MethodDefinition,
}
