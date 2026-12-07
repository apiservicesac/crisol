use crisol_core::{CodeTerm, ModuleManifest};
use crisol_orm::{Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};

use crate::models::{CountryStateUbigeo, LookupSettings, PartnerTaxpayer};
use crate::services::TaxpayerLookup;

/// Registers the Peruvian extensions, data, views and translations, and the
/// RUC/DNI lookup of contacts.
pub struct PeruLocalizationModule;

impl PeruLocalizationModule {
    pub const NAME: &'static str = "l10n_pe";
    pub const DEPENDS: [&'static str; 1] = ["base"];
}

impl Module for PeruLocalizationModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(
            Self::NAME,
            env!("CARGO_PKG_VERSION"),
            "Peru: INEI ubigeo codes, Spanish (Peru), the Peruvian sol and RUC/DNI lookups",
        )
        .depends(&Self::DEPENDS)
        .shortdesc("Peru - Localization")
        .description("Peruvian departments with their INEI ubigeo codes, Spanish (Peru) and the Peruvian sol.")
        .author("Crisol")
        .category("Localization")
        .license("Other OSI approved licence")
        .icon("flag")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(CountryStateUbigeo::extension());
        registry.extend(PartnerTaxpayer::extension());
        registry.extend(LookupSettings::extension());
        PartnerTaxpayer::register_methods(registry);
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![
            ModuleDataFile::new(
                "data/res_country_state_data.xml",
                include_str!("../data/res_country_state_data.xml"),
            ),
            ModuleDataFile::new(
                "data/l10n_pe_data.xml",
                include_str!("../data/l10n_pe_data.xml"),
            ),
            ModuleDataFile::new(
                "views/res_country_state_views.xml",
                include_str!("../views/res_country_state_views.xml"),
            ),
            ModuleDataFile::new(
                "views/res_partner_views.xml",
                include_str!("../views/res_partner_views.xml"),
            ),
            ModuleDataFile::new(
                "views/res_config_settings_views.xml",
                include_str!("../views/res_config_settings_views.xml"),
            ),
        ]
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        vec![
            ModuleTranslationFile::new("i18n/es.po", include_str!("../i18n/es.po")),
            ModuleTranslationFile::new("i18n/es_PE.po", include_str!("../i18n/es_PE.po")),
            ModuleTranslationFile::new("i18n/l10n_pe.pot", include_str!("../i18n/l10n_pe.pot")),
        ]
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        TaxpayerLookup::MESSAGES.to_vec()
    }
}
