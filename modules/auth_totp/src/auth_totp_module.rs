use std::sync::Arc;

use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{RateLimitLog, TotpWizard, TrustedDevice, UserTotp};
use crate::routes::SecondFactorRoute;
use crate::services::{TotpActivation, TotpLogin, TotpRateLimit, TrustedDeviceRevoker};

/// Registers two-factor authentication: the users' secret, the activation
/// dialog, trusted browsers, the rate limit and the login's second step.
pub struct AuthTotpModule;

#[module(manifest = "manifest.toml")]
impl Module for AuthTotpModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(TrustedDevice::definition());
        registry.model(RateLimitLog::definition());
        registry.model(TotpWizard::definition());
        registry.extend(UserTotp::extension());
        UserTotp::register_methods(registry);
        TotpWizard::register_methods(registry);
        registry.record_observer(Arc::new(TrustedDeviceRevoker));
        registry.route(SecondFactorRoute);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = TotpActivation::MESSAGES.to_vec();
        terms.extend(TotpLogin::MESSAGES);
        terms.push(TotpRateLimit::CODE_CHECK_REACHED);
        terms.push(TotpRateLimit::SEND_EMAIL_REACHED);
        terms
    }
}
