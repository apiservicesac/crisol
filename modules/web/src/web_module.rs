use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{DocumentLayout, ReportLayout};

/// Registers the report layouts, their templates and the Document Layout
/// wizard of General Settings ▸ Companies.
pub struct WebModule;

#[module(manifest = "manifest.toml")]
impl Module for WebModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(ReportLayout::definition());
        registry.model(DocumentLayout::definition().onchange(
            &DocumentLayout::ONCHANGE_FIELDS,
            DocumentLayout::ONCHANGE_METHOD,
        ));
        DocumentLayout::register_methods(registry);
    }
}
