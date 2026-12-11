use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{MailThreadPhone, PartnerPhone};
use crate::services::{PhoneNumberError, PhoneSearch};

pub struct PhoneValidationModule;

#[module(manifest = "manifest.toml")]
impl Module for PhoneValidationModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(MailThreadPhone::definition());
        registry.extend(PartnerPhone::extension().onchange(
            &PartnerPhone::ONCHANGE_FIELDS,
            PartnerPhone::ONCHANGE_METHOD,
        ));
        MailThreadPhone::register_methods(registry);
        PartnerPhone::register_methods(registry);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = PhoneNumberError::MESSAGES.to_vec();
        terms.push(PhoneSearch::TOO_SHORT);
        terms
    }
}
