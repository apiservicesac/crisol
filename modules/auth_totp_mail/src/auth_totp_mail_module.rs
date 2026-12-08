use std::sync::Arc;

use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{TotpMailSettings, UserTotpMail};
use crate::routes::SecondFactorResendRoute;
use crate::services::{SecurityUpdateNotifier, TotpInvitations, TotpMailLogin};

/// Registers the second factor by email, its policy setting, the security
/// update emails and the invitation to use 2FA.
pub struct AuthTotpMailModule;

#[module(manifest = "manifest.toml")]
impl Module for AuthTotpMailModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(UserTotpMail::extension());
        registry.extend(TotpMailSettings::extension().onchange(
            &TotpMailSettings::ONCHANGE_FIELDS,
            TotpMailSettings::ONCHANGE_METHOD,
        ));
        UserTotpMail::register_methods(registry);
        TotpMailSettings::register_methods(registry);
        registry.record_observer(Arc::new(SecurityUpdateNotifier));
        registry.route(SecondFactorResendRoute);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = SecurityUpdateNotifier::MESSAGES.to_vec();
        terms.extend(TotpMailLogin::MESSAGES);
        terms.push(TotpInvitations::SENT);
        terms
    }
}
