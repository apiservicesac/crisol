use std::sync::Arc;

use crisol_core::{CodeTerm, ModelExtension};
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{MailThreadPhone, PartnerPhone, PhoneBlacklist, PhoneBlacklistRemove};
use crate::services::{
    PhoneBlacklistEntries, PhoneBlacklistNormalizer, PhoneNumberError, PhoneSearch,
};

pub struct PhoneValidationModule;

#[module(manifest = "manifest.toml")]
impl Module for PhoneValidationModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(MailThreadPhone::definition());
        registry.model(PhoneBlacklist::definition().onchange(
            &PhoneBlacklist::ONCHANGE_FIELDS,
            PhoneBlacklist::ONCHANGE_METHOD,
        ));
        registry.model(PhoneBlacklistRemove::definition());
        registry.extend(
            ModelExtension::new(PhoneBlacklist::NAME)
                .tracking("number", 1)
                .tracking("active", 2),
        );
        registry.extend(PartnerPhone::extension().onchange(
            &PartnerPhone::ONCHANGE_FIELDS,
            PartnerPhone::ONCHANGE_METHOD,
        ));
        MailThreadPhone::register_methods(registry);
        PartnerPhone::register_methods(registry);
        PhoneBlacklistRemove::register_methods(registry);
        PhoneBlacklist::register_methods(registry);
        registry.record_observer(Arc::new(PhoneBlacklistNormalizer));
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = PhoneNumberError::MESSAGES.to_vec();
        terms.push(PhoneSearch::TOO_SHORT);
        terms.extend(PhoneBlacklistEntries::MESSAGES);
        terms
    }
}
