use crisol_core::CodeTerm;
use crisol_hooks::Routes;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{PortalAccount, PortalMixin, PortalShare, PortalWizard};
use crate::routes::PortalDocumentRoute;
use crate::services::{PortalAccounts, PortalDetails, PortalShares};

pub struct PortalModule;

#[module(manifest = "manifest.toml")]
impl Module for PortalModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(PortalMixin::definition());
        registry.model(PortalWizard::definition());
        registry.model(PortalShare::definition());
        registry.model(PortalAccount::definition());
        PortalMixin::register_methods(registry);
        PortalWizard::register_methods(registry);
        PortalShare::register_methods(registry);
        PortalAccount::register_methods(registry);
        Routes::register(registry, PortalDocumentRoute);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        [
            PortalAccounts::MESSAGES.as_slice(),
            PortalShares::MESSAGES.as_slice(),
            PortalDetails::MESSAGES.as_slice(),
        ]
        .concat()
    }
}
