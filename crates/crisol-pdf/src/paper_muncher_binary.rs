use std::path::{Path, PathBuf};
use std::process::Stdio;

use crisol_orm::OrmError;
use tokio::process::Command;

/// Where the `paper-muncher` program is: the path given, else the first
/// one on `PATH`, else where its Debian and Ubuntu packages install it.
pub struct PaperMuncherBinary;

impl PaperMuncherBinary {
    pub(crate) const PROGRAM: &'static str = "paper-muncher";
    pub(crate) const PACKAGE_PATH: &'static str = "/opt/paper-muncher/bin/paper-muncher";
    pub(crate) const VERSION_PREFIX: &'static str = "paper-muncher v";

    pub fn locate(configured: Option<&Path>) -> Result<PathBuf, OrmError> {
        if let Some(path) = configured {
            return match path.is_file() {
                true => Ok(path.to_owned()),
                false => Err(OrmError::Pdf(format!(
                    "Paper Muncher is not at {}",
                    path.display()
                ))),
            };
        }
        std::env::var_os("PATH")
            .iter()
            .flat_map(std::env::split_paths)
            .map(|directory| directory.join(Self::PROGRAM))
            .chain([PathBuf::from(Self::PACKAGE_PATH)])
            .find(|candidate| candidate.is_file())
            .ok_or_else(|| {
                OrmError::Pdf(format!(
                    "Paper Muncher is not installed: `{}` is neither on PATH nor at {}",
                    Self::PROGRAM,
                    Self::PACKAGE_PATH
                ))
            })
    }

    /// The version the program says it is (`0.10.0`).
    pub async fn version(path: &Path) -> Result<String, OrmError> {
        let output = Command::new(path)
            .arg("--version")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .await
            .map_err(|error| {
                OrmError::Pdf(format!(
                    "cannot run Paper Muncher at {}: {error}",
                    path.display()
                ))
            })?;
        String::from_utf8_lossy(&output.stdout)
            .trim()
            .strip_prefix(Self::VERSION_PREFIX)
            .map(str::to_owned)
            .ok_or_else(|| OrmError::Pdf(format!("{} is not Paper Muncher", path.display())))
    }
}
