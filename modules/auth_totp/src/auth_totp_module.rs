use std::sync::Arc;

use crisol_core::{CodeTerm, ModuleManifest};
use crisol_orm::{Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};

use crate::models::{RateLimitLog, TotpWizard, TrustedDevice, UserTotp};
use crate::services::{TotpActivation, TotpLogin, TotpRateLimit, TrustedDeviceRevoker};

/// Registers two-factor authentication: the users' secret, the activation
/// dialog, trusted browsers, the rate limit and the login's second step.
pub struct AuthTotpModule;

impl AuthTotpModule {
    pub const NAME: &'static str = "auth_totp";
    pub const DEPENDS: [&'static str; 1] = ["base"];
}

impl Module for AuthTotpModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(Self::NAME, env!("CARGO_PKG_VERSION"), "Add two-factor authentication")
            .depends(&Self::DEPENDS)
            .shortdesc("Two-Factor Authentication (TOTP)")
            .description(
                "Two-factor authentication with an authenticator app: a code that changes every 30 seconds after the password.",
            )
            .author("Crisol")
            .category("Hidden/Tools")
            .license("Other OSI approved licence")
            .icon("shield-check")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(TrustedDevice::definition());
        registry.model(RateLimitLog::definition());
        registry.model(TotpWizard::definition());
        registry.extend(UserTotp::extension());
        UserTotp::register_methods(registry);
        TotpWizard::register_methods(registry);
        registry.record_observer(Arc::new(TrustedDeviceRevoker));
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![
            ModuleDataFile::new(
                "security/auth_totp_security.xml",
                include_str!("../security/auth_totp_security.xml"),
            ),
            ModuleDataFile::new(
                "views/auth_totp_wizard_views.xml",
                include_str!("../views/auth_totp_wizard_views.xml"),
            ),
            ModuleDataFile::new(
                "views/res_users_views.xml",
                include_str!("../views/res_users_views.xml"),
            ),
        ]
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        vec![
            ModuleTranslationFile::new("i18n/es.po", include_str!("../i18n/es.po")),
            ModuleTranslationFile::new("i18n/auth_totp.pot", include_str!("../i18n/auth_totp.pot")),
        ]
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = TotpActivation::MESSAGES.to_vec();
        terms.extend(TotpLogin::MESSAGES);
        terms.push(TotpRateLimit::CODE_CHECK_REACHED);
        terms.push(TotpRateLimit::SEND_EMAIL_REACHED);
        terms
    }
}
