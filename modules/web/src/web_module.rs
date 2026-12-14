use crisol_hooks::Routes;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{DocumentLayout, ReportLayout, UserColorScheme, UserSettingsColorScheme};
use crate::routes::CompanyBrandRoute;

pub struct WebModule;

#[module(manifest = "manifest.toml")]
impl Module for WebModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(ReportLayout::definition());
        registry.model(
            DocumentLayout::definition()
                .onchange(
                    &DocumentLayout::ONCHANGE_FIELDS,
                    DocumentLayout::ONCHANGE_METHOD,
                )
                .onchange(
                    &DocumentLayout::LOGO_ONCHANGE_FIELDS,
                    DocumentLayout::LOGO_ONCHANGE_METHOD,
                ),
        );
        DocumentLayout::register_methods(registry);
        registry.extend(UserSettingsColorScheme::extension());
        registry.extend(UserColorScheme::extension());
        Routes::register(registry, CompanyBrandRoute);
    }
}
