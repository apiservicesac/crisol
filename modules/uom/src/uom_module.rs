use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::Uom;
use crate::services::UomConversion;

pub struct UomModule;

#[module(manifest = "manifest.toml")]
impl Module for UomModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(Uom::definition());
        Uom::register_methods(registry);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        UomConversion::MESSAGES.to_vec()
    }
}
