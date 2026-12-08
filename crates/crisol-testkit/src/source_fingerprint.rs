use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// A short hash of the content of the workspace sources (the path and
/// content of every file of the crates and modules, and the workspace's
/// `Cargo.toml` and `Cargo.lock`), so template databases built from an
/// older version of the code are never reused. Only content counts, never a
/// modification time: checking files out again (as `git rebase -x` does on
/// every commit) or touching them keeps the fingerprint.
pub struct SourceFingerprint {
    build_sources: String,
}

impl SourceFingerprint {
    pub const LENGTH: usize = 12;
    const SOURCE_DIRECTORIES: [&'static str; 2] = ["crates", "modules"];
    const SOURCE_FILES: [&'static str; 2] = ["Cargo.toml", "Cargo.lock"];
    const SKIPPED_DIRECTORIES: [&'static str; 2] = ["target", "node_modules"];

    /// The fingerprint of this checkout.
    pub fn of_workspace() -> Self {
        Self::of(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
    }

    /// The fingerprint of the workspace at `root`.
    pub fn of(root: &Path) -> Self {
        let mut files: Vec<PathBuf> = Self::SOURCE_FILES.iter().map(PathBuf::from).collect();
        for directory in Self::SOURCE_DIRECTORIES {
            Self::collect(root, Path::new(directory), &mut files);
        }
        Self {
            build_sources: Self::digest(root, files),
        }
    }

    /// The fingerprint template databases are named after.
    pub fn build_sources(&self) -> &str {
        &self.build_sources
    }

    /// A hash of the path and content of `files` (relative to `root`), in
    /// path order.
    fn digest(root: &Path, mut files: Vec<PathBuf>) -> String {
        files.sort();
        let mut hasher = Sha256::new();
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

    /// Every file below `directory` (relative to `root`), skipping hidden
    /// and build directories.
    fn collect(root: &Path, directory: &Path, files: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(root.join(directory)) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') || Self::SKIPPED_DIRECTORIES.contains(&name.as_ref()) {
                continue;
            }
            let relative = directory.join(entry.file_name());
            if entry.path().is_dir() {
                Self::collect(root, &relative, files);
            } else {
                files.push(relative);
            }
        }
    }
}
