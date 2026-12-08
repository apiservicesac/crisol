use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{PartnerSignup, UserSignup};
use crate::routes::{PasswordResetRoute, SignupInfoRoute, SignupRoute};
use crate::services::{SignupAccounts, SignupInvitations};

/// Registers the signup links of contacts, the invitation and password
/// reset emails, the buttons of the user form and the signup and password
/// reset routes.
pub struct AuthSignupModule;

#[module(manifest = "manifest.toml")]
impl Module for AuthSignupModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(PartnerSignup::extension());
        registry.extend(UserSignup::extension());
        UserSignup::register_methods(registry);
        registry.route(SignupInfoRoute);
        registry.route(SignupRoute);
        registry.route(PasswordResetRoute);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = SignupInvitations::MESSAGES.to_vec();
        terms.push(SignupAccounts::INVALID_TOKEN);
        terms
    }
}
