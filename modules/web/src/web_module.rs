use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{DocumentLayout, ReportLayout, UserColorScheme, UserSettingsColorScheme};

/// Registers the report layouts, their templates, the Document Layout
/// wizard of General Settings ▸ Companies and the users' color scheme.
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
        registry.extend(UserSettingsColorScheme::extension());
        registry.extend(UserColorScheme::extension());
    }
}
