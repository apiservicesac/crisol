use std::path::{Path, PathBuf};
use std::str::FromStr;

use sqlx::postgres::PgConnectOptions;

/// Where a database keeps its attachment contents: `--filestore` when given,
/// otherwise `filestore/<database name>`, so two databases never share (and
/// garbage-collect) each other's files.
pub(crate) struct FilestoreLocation;

impl FilestoreLocation {
    pub(crate) const DEFAULT_ROOT: &'static str = "filestore";

    pub(crate) fn resolve(
        explicit: Option<&Path>,
        database_url: &str,
    ) -> Result<PathBuf, Box<dyn std::error::Error>> {
        if let Some(directory) = explicit {
            return Ok(directory.to_path_buf());
        }
        let options = PgConnectOptions::from_str(database_url)?;
        let database = options
            .get_database()
            .ok_or("the database URL names no database: pass --filestore")?;
        Ok(Path::new(Self::DEFAULT_ROOT).join(database))
    }
}
