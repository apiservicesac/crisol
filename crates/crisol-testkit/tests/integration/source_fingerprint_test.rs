use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crisol_testkit::SourceFingerprint;

/// A throwaway workspace: a kernel crate, a module and the server, each
/// with its tests, plus the web client and the docs.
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
        (
            "crates/crisol-server/src/lib.rs",
            "pub struct CrisolServer;",
        ),
        (
            "crates/crisol-server/tests/integration/main.rs",
            "mod api_test;",
        ),
        ("modules/base/manifest.toml", "name = \"base\""),
        ("modules/base/data/res_partner.xml", "<odoo/>"),
        (
            "modules/base/tests/integration/main.rs",
            "mod partner_test;",
        ),
        ("web/src/main.ts", "start();"),
        ("docs/01-architecture.md", "# Architecture"),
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

/// Every fingerprint of the workspace: the build sources', then each crate's.
fn fingerprints(root: &Path) -> Vec<String> {
    let fingerprint = SourceFingerprint::of(root);
    let mut fingerprints = vec![fingerprint.build_sources().to_owned()];
    for file in [
        "crates/crisol-orm/tests/integration/main.rs",
        "crates/crisol-server/tests/integration/main.rs",
        "modules/base/tests/integration/main.rs",
    ] {
        fingerprints.push(fingerprint.of_crate_holding(Path::new(file)).to_owned());
    }
    fingerprints
}

#[test]
fn the_same_content_keeps_its_fingerprints_whatever_the_modification_time() {
    let root = workspace("touched");
    let before = fingerprints(&root);
    let later = SystemTime::now() + Duration::from_secs(3600);
    for file in [
        "Cargo.lock",
        "crates/crisol-orm/src/lib.rs",
        "modules/base/data/res_partner.xml",
        "modules/base/tests/integration/main.rs",
    ] {
        File::options()
            .write(true)
            .open(root.join(file))
            .unwrap()
            .set_modified(later)
            .unwrap();
    }
    write(
        &root,
        "crates/crisol-server/src/lib.rs",
        "pub struct CrisolServer;",
    );
    assert_eq!(fingerprints(&root), before);
}

#[test]
fn a_content_change_in_the_build_sources_changes_every_fingerprint() {
    for (file, content) in [
        ("Cargo.lock", "version = 5"),
        ("crates/crisol-orm/src/lib.rs", "pub struct Registry(u8);"),
        ("modules/base/data/res_partner.xml", "<odoo></odoo>"),
        ("modules/base/data/res_bank.xml", "<odoo/>"),
    ] {
        let root = workspace("build-source");
        let before = fingerprints(&root);
        write(&root, file, content);
        let after = fingerprints(&root);
        for (before, after) in before.iter().zip(&after) {
            assert_ne!(before, after, "`{file}` changed");
        }
    }
}

#[test]
fn a_change_outside_the_build_sources_changes_only_its_crate_fingerprint() {
    for (file, changed_crate) in [
        ("crates/crisol-orm/tests/integration/main.rs", Some(1)),
        ("crates/crisol-server/src/lib.rs", Some(2)),
        ("crates/crisol-server/tests/integration/main.rs", Some(2)),
        ("modules/base/tests/integration/partner_test.rs", Some(3)),
        ("web/src/main.ts", None),
        ("docs/01-architecture.md", None),
    ] {
        let root = workspace("outside");
        let before = fingerprints(&root);
        write(&root, file, "changed");
        let after = fingerprints(&root);
        for (index, (before, after)) in before.iter().zip(&after).enumerate() {
            assert_eq!(
                before != after,
                changed_crate == Some(index),
                "`{file}` changed fingerprint {index}"
            );
        }
    }
}

#[test]
fn only_workspace_modules_are_covered_by_the_build_sources() {
    let root = workspace("modules");
    let fingerprint = SourceFingerprint::of(&root);
    assert!(fingerprint.covers_module("base"));
    assert!(!fingerprint.covers_module("sales"));
    assert!(!fingerprint.covers_module("crisol-orm"));
}

/// The crates left out of the build sources must never run while a
/// template builds: no other crate depends on them.
#[test]
fn no_crate_of_the_build_sources_depends_on_an_unbuilt_crate() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let unbuilt_packages: Vec<&str> = SourceFingerprint::UNBUILT_CRATES
        .iter()
        .map(|directory| directory.rsplit('/').next().unwrap())
        .collect();
    for directory in ["crates", "modules"] {
        for entry in std::fs::read_dir(root.join(directory)).unwrap() {
            let crate_directory = format!("{directory}/{}", entry.unwrap().file_name().display());
            if SourceFingerprint::UNBUILT_CRATES.contains(&crate_directory.as_str()) {
                continue;
            }
            let manifest =
                std::fs::read_to_string(root.join(&crate_directory).join("Cargo.toml")).unwrap();
            let mut section = "";
            for line in manifest.lines().map(str::trim) {
                if line.starts_with('[') {
                    section = line;
                    continue;
                }
                let dependency = line.split(['.', ' ', '=']).next().unwrap_or_default();
                assert!(
                    section == "[dev-dependencies]" || !unbuilt_packages.contains(&dependency),
                    "{crate_directory} depends on {dependency}, left out of the build sources"
                );
            }
        }
    }
}
