use std::path::Path;

use crate::{DeclarativeModule, LoaderError, ManifestFile};

/// A folder of module folders (Odoo's `addons_path`).
pub struct AddonsDirectory;

impl AddonsDirectory {
    pub fn scan(path: &Path) -> Result<Vec<DeclarativeModule>, LoaderError> {
        let entries = std::fs::read_dir(path).map_err(|error| LoaderError::File {
            path: path.display().to_string(),
            reason: error.to_string(),
        })?;
        let mut directories: Vec<_> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|directory| directory.join(ManifestFile::FILE_NAME).is_file())
            .collect();
        directories.sort();
        directories
            .iter()
            .map(|directory| DeclarativeModule::load(directory))
            .collect()
    }
}
