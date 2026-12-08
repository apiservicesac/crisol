use crisol_core::ModelExtension;

/// A module's extension of a model declared by another module (`#[extend]`).
pub(crate) struct ExtensionRegistration {
    pub(crate) module: String,
    pub(crate) extension: ModelExtension,
}
