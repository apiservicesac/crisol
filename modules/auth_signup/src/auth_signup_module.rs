use crisol_core::{CodeTerm, ModuleManifest};
use crisol_orm::{Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};

use crate::models::{PartnerSignup, UserSignup};
use crate::services::{SignupAccounts, SignupInvitations};

/// Registers the signup links of contacts, the invitation and password
/// reset emails, and the buttons of the user form.
pub struct AuthSignupModule;

impl AuthSignupModule {
    pub const NAME: &'static str = "auth_signup";
    pub const DEPENDS: [&'static str; 2] = ["base", "mail"];
}

impl Module for AuthSignupModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(
            Self::NAME,
            env!("CARGO_PKG_VERSION"),
            "Invitations and password resets by email",
        )
        .depends(&Self::DEPENDS)
        .auto_install()
        .shortdesc("Signup")
        .description("Invite users by email and let them reset their password with a link.")
        .author("Crisol")
        .category("Hidden/Tools")
        .license("Other OSI approved licence")
        .icon("user-plus")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(PartnerSignup::extension());
        registry.extend(UserSignup::extension());
        UserSignup::register_methods(registry);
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
        ]
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        vec![
            ModuleTranslationFile::new("i18n/es.po", include_str!("../i18n/es.po")),
            ModuleTranslationFile::new(
                "i18n/auth_signup.pot",
                include_str!("../i18n/auth_signup.pot"),
            ),
        ]
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = SignupInvitations::MESSAGES.to_vec();
        terms.push(SignupAccounts::INVALID_TOKEN);
        terms
    }
}
