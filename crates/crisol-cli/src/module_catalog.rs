use std::path::Path;
use std::sync::Arc;

use crisol_loader::{AddonsDirectory, DeclarativeModule, LoaderError};
use crisol_module_auth_signup::AuthSignupModule;
use crisol_module_auth_totp::AuthTotpModule;
use crisol_module_auth_totp_mail::AuthTotpMailModule;
use crisol_module_base::BaseModule;
use crisol_module_l10n_pe::PeruLocalizationModule;
use crisol_module_mail::MailModule;
use crisol_module_phone_validation::PhoneValidationModule;
use crisol_module_sms::SmsModule;
use crisol_module_web::WebModule;
use crisol_orm::Module;

/// Modules available to this binary: the compiled ones plus the XML-only
/// modules found in the addons path.
pub(crate) struct ModuleCatalog {
    declarative: Vec<DeclarativeModule>,
}

impl ModuleCatalog {
    pub(crate) fn load(addons_path: Option<&Path>) -> Result<Self, LoaderError> {
        let declarative = match addons_path {
            Some(path) => AddonsDirectory::scan(path)?,
            None => Vec::new(),
        };
        Ok(Self { declarative })
    }

    pub(crate) fn modules(&self) -> Vec<&dyn Module> {
        let mut modules: Vec<&dyn Module> = vec![
            &BaseModule,
            &WebModule,
            &PeruLocalizationModule,
            &MailModule,
            &AuthSignupModule,
            &PhoneValidationModule,
            &SmsModule,
            &AuthTotpModule,
            &AuthTotpMailModule,
        ];
        modules.extend(self.declarative.iter().map(|module| module as &dyn Module));
        modules
    }

    /// The same modules, owned, for a server that installs modules while it runs.
    pub(crate) fn shared_modules(&self) -> Vec<Arc<dyn Module>> {
        let mut modules: Vec<Arc<dyn Module>> = vec![
            Arc::new(BaseModule),
            Arc::new(WebModule),
            Arc::new(PeruLocalizationModule),
            Arc::new(MailModule),
            Arc::new(AuthSignupModule),
            Arc::new(PhoneValidationModule),
            Arc::new(SmsModule),
            Arc::new(AuthTotpModule),
            Arc::new(AuthTotpMailModule),
        ];
        modules.extend(
            self.declarative
                .iter()
                .map(|module| Arc::new(module.clone()) as Arc<dyn Module>),
        );
        modules
    }
}
