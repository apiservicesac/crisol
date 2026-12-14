use std::path::Path;

use crisol_core::ModuleManifest;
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

#[test]
fn compiled_modules_match_their_manifest_files() {
    let modules: [&dyn Module; 19] = [
        &BaseModule,
        &WebModule,
        &L10nPeModule,
        &BusModule,
        &BaseImportModule,
        &BaseAddressExtendedModule,
        &UomModule,
        &ResourceModule,
        &ProductModule,
        &AnalyticModule,
        &CertificateModule,
        &PortalModule,
        &DigestModule,
        &MailModule,
        &AuthSignupModule,
        &PhoneValidationModule,
        &SmsModule,
        &AuthTotpModule,
        &AuthTotpMailModule,
    ];
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modules");
    for module in modules {
        let declared = module.manifest();
        let folder = root.join(&declared.name);
        let content = std::fs::read_to_string(folder.join(ModuleManifest::FILE_NAME)).unwrap();
        let file = ModuleManifest::from_toml(&content).unwrap();
        let data: Vec<String> = module
            .data_files()
            .into_iter()
            .map(|file| file.path)
            .collect();
        let renamed: Vec<String> = module
            .renamed_identifiers()
            .into_iter()
            .map(|file| file.path)
            .collect();
        let translations: Vec<String> = module
            .translation_files()
            .into_iter()
            .map(|file| file.path)
            .collect();
        let mut on_disk = Vec::new();
        for i18n in ["i18n", "i18n_extra"] {
            if let Ok(entries) = std::fs::read_dir(folder.join(i18n)) {
                for entry in entries {
                    let name = entry.unwrap().file_name().into_string().unwrap();
                    if name.ends_with(".po") || name.ends_with(".pot") {
                        on_disk.push(format!("{i18n}/{name}"));
                    }
                }
            }
        }
        on_disk.sort();
        let mut sorted = translations;
        sorted.sort();
        assert_eq!(
            ModuleManifest {
                data,
                renamed_identifiers: renamed,
                ..declared.clone()
            },
            file,
            "{}",
            declared.name
        );
        assert_eq!(sorted, on_disk, "translation files of {}", declared.name);
    }
}
