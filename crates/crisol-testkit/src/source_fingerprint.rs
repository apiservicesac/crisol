use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

pub struct SourceFingerprint {
    root: PathBuf,
    build_sources: String,
    crates: BTreeMap<PathBuf, String>,
}

impl SourceFingerprint {
    pub const LENGTH: usize = 12;
    pub const UNBUILT_CRATES: [&'static str; 3] = [
        "crates/crisol-cli",
        "crates/crisol-pdf",
        "crates/crisol-server",
    ];
    const CRATE_DIRECTORIES: [&'static str; 2] = ["crates", "modules"];
    const MODULE_DIRECTORY: &'static str = "modules";
    const WORKSPACE_FILES: [&'static str; 2] = ["Cargo.toml", "Cargo.lock"];
    const TESTS_DIRECTORY: &'static str = "tests";
    const SKIPPED_DIRECTORIES: [&'static str; 2] = ["target", "node_modules"];

    pub fn of_workspace() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        Self::of(&std::fs::canonicalize(&root).unwrap_or(root))
    }

    pub fn of(root: &Path) -> Self {
        let mut build_files: Vec<PathBuf> =
            Self::WORKSPACE_FILES.iter().map(PathBuf::from).collect();
        let mut crate_directories = Vec::new();
        for directory in Self::CRATE_DIRECTORIES {
            for entry in Self::entries(root, Path::new(directory)) {
                let relative = Path::new(directory).join(entry.file_name());
                if entry.path().is_dir() {
                    crate_directories.push(relative);
                } else {
                    build_files.push(relative);
                }
            }
        }
        for crate_directory in &crate_directories {
            if !Self::is_unbuilt(crate_directory) {
                let tests = crate_directory.join(Self::TESTS_DIRECTORY);
                Self::collect(root, crate_directory, Some(&tests), &mut build_files);
            }
        }
        let build_sources = Self::digest(root, "", build_files);
        let crates = crate_directories
            .into_iter()
            .map(|crate_directory| {
                let mut files = Vec::new();
                Self::collect(root, &crate_directory, None, &mut files);
                let fingerprint = Self::digest(root, &build_sources, files);
                (crate_directory, fingerprint)
            })
            .collect();
        Self {
            root: root.to_path_buf(),
            build_sources,
            crates,
        }
    }

    pub fn build_sources(&self) -> &str {
        &self.build_sources
    }

    pub fn of_crate_holding(&self, file: &Path) -> &str {
        let file = file.strip_prefix(&self.root).unwrap_or(file);
        self.crates
            .iter()
            .find(|(crate_directory, _)| file.starts_with(crate_directory))
            .map(|(_, fingerprint)| fingerprint.as_str())
            .expect("templates are built by code of a workspace crate")
    }

    pub fn covers_module(&self, name: &str) -> bool {
        self.crates
            .contains_key(&Path::new(Self::MODULE_DIRECTORY).join(name))
    }

    pub fn current(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.build_sources.as_str()).chain(self.crates.values().map(String::as_str))
    }

    fn is_unbuilt(crate_directory: &Path) -> bool {
        Self::UNBUILT_CRATES
            .iter()
            .any(|unbuilt| Path::new(unbuilt) == crate_directory)
    }

    fn digest(root: &Path, seed: &str, mut files: Vec<PathBuf>) -> String {
        files.sort();
        let mut hasher = Sha256::new();
        hasher.update(seed.as_bytes());
        for file in &files {
            let content = std::fs::read(root.join(file)).unwrap_or_default();
            hasher.update(file.to_string_lossy().as_bytes());
            hasher.update([0]);
            hasher.update((content.len() as u64).to_le_bytes());
            hasher.update(&content);
        }
        hasher
            .finalize()
            .iter()
            .take(Self::LENGTH / 2)
            .fold(String::new(), |mut digits, byte| {
                digits.push(char::from_digit(u32::from(byte >> 4), 16).unwrap_or('0'));
                digits.push(char::from_digit(u32::from(byte & 0xf), 16).unwrap_or('0'));
                digits
            })
    }

    fn collect(root: &Path, directory: &Path, excluded: Option<&Path>, files: &mut Vec<PathBuf>) {
        for entry in Self::entries(root, directory) {
            let relative = directory.join(entry.file_name());
            if excluded.is_some_and(|excluded| excluded == relative) {
                continue;
            }
            if entry.path().is_dir() {
                Self::collect(root, &relative, excluded, files);
            } else {
                files.push(relative);
            }
        }
    }

    fn entries(root: &Path, directory: &Path) -> impl Iterator<Item = std::fs::DirEntry> {
        std::fs::read_dir(root.join(directory))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                !name.starts_with('.') && !Self::SKIPPED_DIRECTORIES.contains(&name.as_ref())
            })
    }
}
