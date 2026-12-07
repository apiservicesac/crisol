use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crisol_module_auth_signup::AuthSignupModule;
use crisol_module_auth_totp::AuthTotpModule;
use crisol_module_auth_totp_mail::AuthTotpMailModule;
use crisol_module_base::BaseModule;
use crisol_module_l10n_pe::L10nPeModule;
use crisol_module_mail::MailModule;
use crisol_module_phone_validation::PhoneValidationModule;
use crisol_module_sms::SmsModule;
use crisol_module_web::WebModule;
use crisol_orm::Module;
use crisol_server::ServerMessages;

/// Every `CodeTerm::new("<module>", "<text>", file!())` written in the
/// sources, by module.
fn declared_terms(root: &Path) -> BTreeMap<String, BTreeSet<String>> {
    let mut files = Vec::new();
    for folder in ["crates", "modules"] {
        collect_sources(&root.join(folder), &mut files);
    }
    let mut terms: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for file in files {
        let content = std::fs::read_to_string(&file).unwrap();
        for declaration in content.split("CodeTerm::new(").skip(1) {
            let mut literals = declaration.split('"');
            let (Some(_), Some(module), Some(_), Some(source)) = (
                literals.next(),
                literals.next(),
                literals.next(),
                literals.next(),
            ) else {
                continue;
            };
            if module.chars().all(|character| {
                character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
            }) {
                terms
                    .entry(module.to_owned())
                    .or_default()
                    .insert(unescape(source));
            }
        }
    }
    terms
}

/// The text of a Rust string literal: line continuations (`\` and the
/// line break with the next line's indentation) and `\n` resolved.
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

/// A message declared in the code but missing from its module's
/// `code_terms()` would never reach the translation files: every declared
/// term is listed (the server's through `ServerMessages`, exported with
/// `base`), and nothing else.
#[test]
fn every_declared_code_term_is_exported_by_its_module() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let declared = declared_terms(&root);
    let modules: [&dyn Module; 9] = [
        &BaseModule,
        &WebModule,
        &L10nPeModule,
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
