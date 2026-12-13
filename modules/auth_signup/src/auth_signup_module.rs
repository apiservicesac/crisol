use crisol_core::CodeTerm;
use crisol_hooks::Routes;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{PartnerSignup, UserSignup};
use crate::routes::{PasswordResetRoute, SignupInfoRoute, SignupRoute};
use crate::services::{SignupAccounts, SignupInvitations};

pub struct AuthSignupModule;

#[module(manifest = "manifest.toml")]
impl Module for AuthSignupModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(PartnerSignup::extension());
        registry.extend(UserSignup::extension());
        UserSignup::register_methods(registry);
        Routes::register(registry, SignupInfoRoute);
        Routes::register(registry, SignupRoute);
        Routes::register(registry, PasswordResetRoute);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = SignupInvitations::MESSAGES.to_vec();
        terms.push(SignupAccounts::INVALID_TOKEN);
        terms
    }
}
