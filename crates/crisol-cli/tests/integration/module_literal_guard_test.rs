use std::collections::BTreeMap;
use std::path::Path;

use crate::support::{ModuleLiteralAllowlist, ModuleVocabulary, RustStringLiterals};

/// Every module word written in a string literal of a kernel crate
/// (`crates/*/src`, comments left out), counted by file and word.
fn module_words_of_kernel(root: &Path) -> BTreeMap<(String, String), usize> {
    let vocabulary = ModuleVocabulary::of_workspace(root);
    let mut files = Vec::new();
    for entry in std::fs::read_dir(root.join("crates")).unwrap() {
        ModuleVocabulary::collect_sources(&entry.unwrap().path().join("src"), &mut files);
    }
    let mut found = BTreeMap::new();
    for file in files {
        let path = file
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        for literal in RustStringLiterals::of(&std::fs::read_to_string(&file).unwrap()) {
            for word in vocabulary.module_words(&literal) {
                *found.entry((path.clone(), word)).or_insert(0) += 1;
            }
        }
    }
    found
}

/// The kernel knows no module: a model, table or external identifier of a
/// module spelled in `crates/*/src` fails, unless the allowlist still
/// carries it from before the kernel was cut loose. The list only shrinks:
/// an entry the code no longer needs fails too, until it is removed
/// (`make snapshots` removes it).
#[test]
fn kernel_crates_name_no_module_beyond_the_allowlist() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let found = module_words_of_kernel(&root);
    let allowlist_file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/integration/module_literal_allowlist.txt");
    let allowlist = ModuleLiteralAllowlist::read(&allowlist_file);
    assert_eq!(
        allowlist.exceeded_by(&found),
        Vec::<String>::new(),
        "kernel crates name a module: use the model's type in a module, a kernel contract \
         or a provider the module registers (docs/01-architecture.md)"
    );
    if std::env::var(ModuleLiteralAllowlist::UPDATE_VARIABLE).is_ok_and(|value| value == "1") {
        allowlist.shrink_to(&found);
        return;
    }
    assert_eq!(
        allowlist.stale_for(&found),
        Vec::<String>::new(),
        "these entries of module_literal_allowlist.txt are no longer used: lower or remove them \
         (make snapshots)"
    );
}

#[test]
fn literals_are_read_without_comments_or_escapes() {
    let source = r##"
        // "res.partner" in a comment
        /* "res.users" /* nested */ "res.groups" */
        let model = "res.company";
        let sql = r#"SELECT 1 FROM "res_partner""#;
        let quote = '"';
        let escaped = "a\nres.country";
        fn lifetime<'a>(text: &'a str) -> &'a str { "base.group_user" }
    "##;
    assert_eq!(
        RustStringLiterals::of(source),
        vec![
            "res.company",
            "SELECT 1 FROM \"res_partner\"",
            "a res.country",
            "base.group_user",
        ]
    );
}
