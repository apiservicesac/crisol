use crisol_core::ConstraintDefinition;

/// A Rust validator a module registers on a model (`#[constraint]`).
pub(crate) struct ConstraintRegistration {
    pub(crate) model: String,
    pub(crate) constraint: ConstraintDefinition,
}
