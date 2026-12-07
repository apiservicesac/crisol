use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{CountryStateUbigeo, LookupSettings, PartnerTaxpayer};
use crate::services::TaxpayerLookup;

/// Registers the Peruvian extensions, data, views and translations, and the
/// RUC/DNI lookup of contacts.
pub struct L10nPeModule;

#[module(manifest = "manifest.toml")]
impl Module for L10nPeModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(CountryStateUbigeo::extension());
        registry.extend(PartnerTaxpayer::extension());
        registry.extend(LookupSettings::extension());
        PartnerTaxpayer::register_methods(registry);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        TaxpayerLookup::MESSAGES.to_vec()
    }
}
