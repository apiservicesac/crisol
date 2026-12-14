use std::sync::Arc;

use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{City, CountryAddressExtended, PartnerAddressExtended};
use crate::services::StreetFieldsProcessor;

pub struct BaseAddressExtendedModule;

#[module(manifest = "manifest.toml")]
impl Module for BaseAddressExtendedModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(City::definition());
        registry.extend(CountryAddressExtended::extension());
        registry.extend(
            PartnerAddressExtended::extension()
                .onchange(
                    &PartnerAddressExtended::STREET_FIELDS,
                    PartnerAddressExtended::STREET_METHOD,
                )
                .onchange(
                    &PartnerAddressExtended::CITY_FIELDS,
                    PartnerAddressExtended::CITY_METHOD,
                ),
        );
        PartnerAddressExtended::register_methods(registry);
        registry.view_processor(Arc::new(StreetFieldsProcessor));
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        StreetFieldsProcessor::PLACEHOLDERS.to_vec()
    }
}
