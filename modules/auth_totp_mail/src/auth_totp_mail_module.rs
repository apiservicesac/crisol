use std::sync::Arc;

use crisol_core::{CodeTerm, ModuleManifest};
use crisol_orm::{Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};

use crate::models::{TotpMailSettings, UserTotpMail};
use crate::services::{SecurityUpdateNotifier, TotpInvitations, TotpMailLogin};

/// Registers the second factor by email, its policy setting, the security
/// update emails and the invitation to use 2FA.
pub struct AuthTotpMailModule;

impl AuthTotpMailModule {
    pub const NAME: &'static str = "auth_totp_mail";
    pub const DEPENDS: [&'static str; 2] = ["auth_totp", "mail"];
}

impl Module for AuthTotpMailModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(Self::NAME, env!("CARGO_PKG_VERSION"), "2FA Invite mail")
            .depends(&Self::DEPENDS)
            .auto_install()
            .shortdesc("2FA Invite mail")
            .description(
                "Invite users to use two-factor authentication, tell them by email when it changes, and require a code by email from those a policy names.",
            )
            .author("Crisol")
            .category("Hidden/Tools")
            .license("Other OSI approved licence")
            .icon("mail")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(UserTotpMail::extension());
        registry.extend(TotpMailSettings::extension().onchange(
            &TotpMailSettings::ONCHANGE_FIELDS,
            TotpMailSettings::ONCHANGE_METHOD,
        ));
        UserTotpMail::register_methods(registry);
        TotpMailSettings::register_methods(registry);
        registry.record_observer(Arc::new(SecurityUpdateNotifier));
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![
            ModuleDataFile::new(
                "data/mail_template_data.xml",
                include_str!("../data/mail_template_data.xml"),
            ),
            ModuleDataFile::new(
                "views/res_users_views.xml",
                include_str!("../views/res_users_views.xml"),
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
            ModuleTranslationFile::new(
                "i18n/auth_totp_mail.pot",
                include_str!("../i18n/auth_totp_mail.pot"),
            ),
        ]
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = SecurityUpdateNotifier::MESSAGES.to_vec();
        terms.extend(TotpMailLogin::MESSAGES);
        terms.push(TotpInvitations::SENT);
        terms
    }
}
