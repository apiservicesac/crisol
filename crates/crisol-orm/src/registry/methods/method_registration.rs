use crate::MethodDefinition;

pub(crate) struct MethodRegistration {
    pub(crate) module: String,
    pub(crate) model: String,
    pub(crate) method: String,
    pub(crate) definition: MethodDefinition,
}
