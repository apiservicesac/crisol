use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crisol_core::{BoxFuture, ContentHash, CrisolError};

use super::AttachmentStore;
use crate::OrmError;

/// Stores contents as files named by their SHA-256 under a directory,
/// fanned out by the first two hex digits: `<directory>/ab/abcd...`.
/// Files are written to a temporary name and renamed, so a reader never
/// sees half a file; a content already present is not written again.
pub struct DiskAttachmentStore {
    directory: PathBuf,
}

impl DiskAttachmentStore {
    pub(crate) const FAN_OUT_DIGITS: usize = 2;
    pub(crate) const TEMPORARY_SUFFIX: &'static str = ".partial";

    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    fn path_of(&self, reference: &str) -> Result<PathBuf, OrmError> {
        if !ContentHash::is_valid(reference) {
            return Err(CrisolError::Validation(format!(
                "`{reference}` is not a content reference"
            ))
            .into());
        }
        Ok(self
            .directory
            .join(&reference[..Self::FAN_OUT_DIGITS])
            .join(reference))
    }

    fn io_error(action: &str, path: &Path, error: std::io::Error) -> OrmError {
        OrmError::Attachment(format!("cannot {action} `{}`: {error}", path.display()))
    }
}

impl AttachmentStore for DiskAttachmentStore {
    fn store<'a>(&'a self, content: &'a [u8]) -> BoxFuture<'a, Result<String, OrmError>> {
        Box::pin(async move {
            let reference = ContentHash::of(content);
            let path = self.path_of(&reference)?;
            if tokio::fs::try_exists(&path).await.unwrap_or(false) {
                return Ok(reference);
            }
            if let Some(parent) = path.parent() {
                tokio::fs::create_dir_all(parent)
                    .await
                    .map_err(|error| Self::io_error("create", parent, error))?;
            }
            let temporary = path.with_extension(Self::TEMPORARY_SUFFIX.trim_start_matches('.'));
            tokio::fs::write(&temporary, content)
                .await
                .map_err(|error| Self::io_error("write", &temporary, error))?;
            tokio::fs::rename(&temporary, &path)
                .await
                .map_err(|error| Self::io_error("rename", &temporary, error))?;
            Ok(reference)
        })
    }

    fn load<'a>(&'a self, reference: &'a str) -> BoxFuture<'a, Result<Vec<u8>, OrmError>> {
        Box::pin(async move {
            let path = self.path_of(reference)?;
            tokio::fs::read(&path)
                .await
                .map_err(|error| Self::io_error("read", &path, error))
        })
    }

    /// Files named like a reference in the fan-out folders; temporary files
    /// and anything else are left alone.
    fn references(&self) -> BoxFuture<'_, Result<Vec<(String, SystemTime)>, OrmError>> {
        Box::pin(async move {
            let mut found = Vec::new();
            let mut folders = match tokio::fs::read_dir(&self.directory).await {
                Ok(folders) => folders,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(found),
                Err(error) => return Err(Self::io_error("list", &self.directory, error)),
            };
            while let Some(folder) = folders
                .next_entry()
                .await
                .map_err(|error| Self::io_error("list", &self.directory, error))?
            {
                let folder_path = folder.path();
                if !folder_path.is_dir() {
                    continue;
                }
                let mut files = tokio::fs::read_dir(&folder_path)
                    .await
                    .map_err(|error| Self::io_error("list", &folder_path, error))?;
                while let Some(file) = files
                    .next_entry()
                    .await
                    .map_err(|error| Self::io_error("list", &folder_path, error))?
                {
                    let name = file.file_name().to_string_lossy().into_owned();
                    if !ContentHash::is_valid(&name) {
                        continue;
                    }
                    let modified = file
                        .metadata()
                        .await
                        .and_then(|metadata| metadata.modified())
                        .map_err(|error| Self::io_error("inspect", &file.path(), error))?;
                    found.push((name, modified));
                }
            }
            Ok(found)
        })
    }

    fn remove<'a>(&'a self, reference: &'a str) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            let path = self.path_of(reference)?;
            match tokio::fs::remove_file(&path).await {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    Err(Self::io_error("delete", &path, error))
                }
                _ => Ok(()),
            }
        })
    }
}
