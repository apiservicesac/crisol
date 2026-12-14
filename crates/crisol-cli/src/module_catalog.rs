use std::path::Path;
use std::sync::Arc;

use crisol_loader::{AddonsDirectory, LoaderError};
use crisol_module_analytic::AnalyticModule;
use crisol_module_auth_signup::AuthSignupModule;
use crisol_module_auth_totp::AuthTotpModule;
use crisol_module_auth_totp_mail::AuthTotpMailModule;
use crisol_module_base::BaseModule;
use crisol_module_base_address_extended::BaseAddressExtendedModule;
use crisol_module_base_import::BaseImportModule;
use crisol_module_bus::BusModule;
use crisol_module_certificate::CertificateModule;
use crisol_module_digest::DigestModule;
use crisol_module_l10n_pe::L10nPeModule;
use crisol_module_mail::MailModule;
use crisol_module_phone_validation::PhoneValidationModule;
use crisol_module_portal::PortalModule;
use crisol_module_product::ProductModule;
use crisol_module_resource::ResourceModule;
use crisol_module_sms::SmsModule;
use crisol_module_uom::UomModule;
use crisol_module_web::WebModule;
use crisol_orm::Module;

pub(crate) struct ModuleCatalog {
    modules: Vec<Arc<dyn Module>>,
}

impl ModuleCatalog {
    pub(crate) fn load(addons_path: Option<&Path>) -> Result<Self, LoaderError> {
        let mut modules: Vec<Arc<dyn Module>> = vec![
            Arc::new(BaseModule),
            Arc::new(WebModule),
            Arc::new(L10nPeModule),
            Arc::new(BusModule),
            Arc::new(BaseImportModule),
            Arc::new(BaseAddressExtendedModule),
            Arc::new(UomModule),
            Arc::new(ResourceModule),
            Arc::new(ProductModule),
            Arc::new(AnalyticModule),
            Arc::new(CertificateModule),
            Arc::new(PortalModule),
            Arc::new(DigestModule),
            Arc::new(MailModule),
            Arc::new(AuthSignupModule),
            Arc::new(PhoneValidationModule),
            Arc::new(SmsModule),
            Arc::new(AuthTotpModule),
            Arc::new(AuthTotpMailModule),
        ];
        if let Some(path) = addons_path {
            modules.extend(
                AddonsDirectory::scan(path)?
                    .into_iter()
                    .map(|module| Arc::new(module) as Arc<dyn Module>),
            );
        }
        Ok(Self { modules })
    }

    pub(crate) fn modules(&self) -> Vec<&dyn Module> {
        self.modules.iter().map(|module| module.as_ref()).collect()
    }

    pub(crate) fn shared_modules(&self) -> Vec<Arc<dyn Module>> {
        self.modules.clone()
    }
}
