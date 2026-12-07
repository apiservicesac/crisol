use crisol_core::{CodeTerm, ModuleManifest};
use crisol_orm::{Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};

use crate::models::{MailThreadPhone, PartnerPhone};
use crate::services::{PhoneNumberError, PhoneSearch};

/// Registers the `mail.thread.phone` mixin, the phone number of contacts
/// and the search of numbers however they were typed.
pub struct PhoneValidationModule;

impl PhoneValidationModule {
    pub const NAME: &'static str = "phone_validation";
    pub const DEPENDS: [&'static str; 2] = ["base", "mail"];
}

impl Module for PhoneValidationModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(
            Self::NAME,
            env!("CARGO_PKG_VERSION"),
            "Validate and format phone numbers",
        )
        .depends(&Self::DEPENDS)
        .auto_install()
        .shortdesc("Phone Numbers Validation")
        .description(
            "Validate and format phone numbers according to their country, and search them however they were typed.",
        )
        .author("Crisol")
        .category("Hidden")
        .license("Other OSI approved licence")
        .icon("phone")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(MailThreadPhone::definition());
        registry.extend(PartnerPhone::extension().onchange(
            &PartnerPhone::ONCHANGE_FIELDS,
            PartnerPhone::ONCHANGE_METHOD,
        ));
        MailThreadPhone::register_methods(registry);
        PartnerPhone::register_methods(registry);
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![
            ModuleDataFile::new(
                "views/res_partner_views.xml",
                include_str!("../views/res_partner_views.xml"),
            ),
            ModuleDataFile::new(
                "views/phone_menus.xml",
                include_str!("../views/phone_menus.xml"),
            ),
        ]
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        vec![
            ModuleTranslationFile::new("i18n/es.po", include_str!("../i18n/es.po")),
            ModuleTranslationFile::new(
                "i18n/phone_validation.pot",
                include_str!("../i18n/phone_validation.pot"),
            ),
        ]
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = PhoneNumberError::MESSAGES.to_vec();
        terms.push(PhoneSearch::TOO_SHORT);
        terms
    }
}
