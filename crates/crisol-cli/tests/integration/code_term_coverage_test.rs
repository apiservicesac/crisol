use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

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
use crisol_server::ServerMessages;

fn declared_terms(root: &Path) -> BTreeMap<String, BTreeSet<String>> {
    let module_names = BTreeMap::from([
        ("AuthSignupModule", AuthSignupModule::NAME),
        ("AuthTotpModule", AuthTotpModule::NAME),
        ("AuthTotpMailModule", AuthTotpMailModule::NAME),
        ("BaseModule", BaseModule::NAME),
        ("BaseImportModule", BaseImportModule::NAME),
        ("UomModule", UomModule::NAME),
        ("BaseAddressExtendedModule", BaseAddressExtendedModule::NAME),
        ("ProductModule", ProductModule::NAME),
        ("AnalyticModule", AnalyticModule::NAME),
        ("CertificateModule", CertificateModule::NAME),
        ("PortalModule", PortalModule::NAME),
        ("DigestModule", DigestModule::NAME),
        ("L10nPeModule", L10nPeModule::NAME),
        ("MailModule", MailModule::NAME),
        ("PhoneValidationModule", PhoneValidationModule::NAME),
        ("SmsModule", SmsModule::NAME),
        ("WebModule", WebModule::NAME),
    ]);
    let mut files = Vec::new();
    for folder in ["crates", "modules"] {
        collect_sources(&root.join(folder), &mut files);
    }
    let mut terms: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for file in files {
        let content = std::fs::read_to_string(&file).unwrap();
        for declaration in content.split("CodeTerm::new(").skip(1) {
            let declaration = declaration.trim_start();
            let (module, rest) = match declaration.strip_prefix('"') {
                Some(quoted) => match quoted.split_once('"') {
                    Some((module, rest)) => (module.to_owned(), rest),
                    None => continue,
                },
                None => match declaration.split_once("::NAME") {
                    Some((type_name, rest)) => match module_names.get(type_name) {
                        Some(module) => (module.to_string(), rest),
                        None => continue,
                    },
                    None => continue,
                },
            };
            let mut literals = rest.split('"');
            let (Some(_), Some(source)) = (literals.next(), literals.next()) else {
                continue;
            };
            if module.chars().all(|character| {
                character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
            }) {
                terms.entry(module).or_default().insert(unescape(source));
            }
        }
    }
    terms
}

fn unescape(literal: &str) -> String {
    let mut text = String::new();
    let mut lines = literal.split("\\\n");
    text.push_str(lines.next().unwrap_or_default());
    for line in lines {
        text.push_str(line.trim_start());
    }
    text.replace("\\n", "\n")
}

fn collect_sources(folder: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() && name != "tests" && name != "target" {
            collect_sources(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

#[test]
fn every_declared_code_term_is_exported_by_its_module() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let declared = declared_terms(&root);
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
    for module in modules {
        let name = module.manifest().name;
        let mut exported: BTreeSet<String> = module
            .code_terms()
            .iter()
            .map(|term| term.source.to_owned())
            .collect();
        if name == BaseModule::NAME {
            exported.extend(
                ServerMessages::ALL
                    .iter()
                    .map(|term| term.source.to_owned()),
            );
        }
        let expected = declared.get(&name).cloned().unwrap_or_default();
        assert_eq!(
            expected.difference(&exported).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "terms of {name} missing from code_terms()"
        );
        assert_eq!(
            exported.difference(&expected).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "terms of {name} exported but not declared"
        );
    }
}
