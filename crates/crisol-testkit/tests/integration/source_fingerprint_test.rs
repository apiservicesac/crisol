use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crisol_testkit::SourceFingerprint;

/// A throwaway workspace: a kernel crate and a module, each with its tests.
fn workspace(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "crisol-source-fingerprint-{name}-{}",
        std::process::id()
    ));
    std::fs::remove_dir_all(&root).ok();
    for (file, content) in [
        ("Cargo.toml", "[workspace]"),
        ("Cargo.lock", "version = 4"),
        ("crates/crisol-orm/Cargo.toml", "[package]"),
        ("crates/crisol-orm/src/lib.rs", "pub struct Registry;"),
        (
            "crates/crisol-orm/tests/integration/main.rs",
            "mod registry_test;",
        ),
        ("modules/base/manifest.toml", "name = \"base\""),
        ("modules/base/data/res_partner.xml", "<odoo/>"),
        (
            "modules/base/tests/integration/main.rs",
            "mod partner_test;",
        ),
    ] {
        write(&root, file, content);
    }
    root
}

fn write(root: &Path, file: &str, content: &str) {
    let path = root.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

fn build_sources(root: &Path) -> String {
    SourceFingerprint::of(root).build_sources().to_owned()
}

#[test]
fn the_same_content_keeps_its_fingerprint_whatever_the_modification_time() {
    let root = workspace("touched");
    let before = build_sources(&root);
    let later = SystemTime::now() + Duration::from_secs(3600);
    for file in [
        "Cargo.lock",
        "crates/crisol-orm/src/lib.rs",
        "modules/base/data/res_partner.xml",
    ] {
        File::options()
            .write(true)
            .open(root.join(file))
            .unwrap()
            .set_modified(later)
            .unwrap();
    }
    write(&root, "modules/base/manifest.toml", "name = \"base\"");
    assert_eq!(build_sources(&root), before);
    assert_eq!(before.len(), SourceFingerprint::LENGTH);
}

#[test]
fn a_content_change_in_the_build_sources_changes_the_fingerprint() {
    for (file, content) in [
        ("Cargo.lock", "version = 5"),
        ("crates/crisol-orm/src/lib.rs", "pub struct Registry(u8);"),
        ("modules/base/data/res_partner.xml", "<odoo></odoo>"),
        ("modules/base/data/res_bank.xml", "<odoo/>"),
    ] {
        let root = workspace("build-source");
        let before = build_sources(&root);
        write(&root, file, content);
        assert_ne!(build_sources(&root), before, "`{file}` changed");
    }
}
