use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A short hash of the workspace sources (path, size and modification time of
/// every file of the crates and modules), so template databases built from an
/// older version of the code are never reused.
pub(crate) struct SourceFingerprint;

impl SourceFingerprint {
    pub(crate) const LENGTH: usize = 12;
    const SOURCE_DIRECTORIES: [&'static str; 2] = ["crates", "modules"];
    const SOURCE_FILES: [&'static str; 2] = ["Cargo.toml", "Cargo.lock"];
    const SKIPPED_DIRECTORIES: [&'static str; 2] = ["target", "node_modules"];

    pub(crate) fn of_workspace() -> String {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut files = Vec::new();
        for directory in Self::SOURCE_DIRECTORIES {
            Self::collect(&root.join(directory), &mut files);
        }
        files.extend(Self::SOURCE_FILES.map(|file| root.join(file)));
        files.sort();
        let mut hasher = DefaultHasher::new();
        for file in &files {
            let metadata = std::fs::metadata(file).ok();
            file.strip_prefix(&root).unwrap_or(file).hash(&mut hasher);
            metadata
                .as_ref()
                .map(|metadata| metadata.len())
                .hash(&mut hasher);
            metadata
                .and_then(|metadata| metadata.modified().ok())
                .and_then(|modified| modified.duration_since(SystemTime::UNIX_EPOCH).ok())
                .hash(&mut hasher);
        }
        let digits = format!("{:016x}", hasher.finish());
        digits[..Self::LENGTH].to_owned()
    }

    /// Every file below `directory`, skipping hidden and build directories.
    fn collect(directory: &Path, files: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') || Self::SKIPPED_DIRECTORIES.contains(&name.as_ref()) {
                continue;
            }
            if path.is_dir() {
                Self::collect(&path, files);
            } else {
                files.push(path);
            }
        }
    }
}
