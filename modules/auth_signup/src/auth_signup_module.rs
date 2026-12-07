use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{PartnerSignup, UserSignup};
use crate::services::{SignupAccounts, SignupInvitations};

/// Registers the signup links of contacts, the invitation and password
/// reset emails, and the buttons of the user form.
pub struct AuthSignupModule;

#[module(manifest = "manifest.toml")]
impl Module for AuthSignupModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(PartnerSignup::extension());
        registry.extend(UserSignup::extension());
        UserSignup::register_methods(registry);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = SignupInvitations::MESSAGES.to_vec();
        terms.push(SignupAccounts::INVALID_TOKEN);
        terms
    }
}
