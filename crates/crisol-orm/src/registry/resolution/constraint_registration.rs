use crisol_core::ConstraintDefinition;

pub(crate) struct ConstraintRegistration {
    pub(crate) model: String,
    pub(crate) constraint: ConstraintDefinition,
}
