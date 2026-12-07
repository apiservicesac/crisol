use serde::Deserialize;

/// Query string of the content and image endpoints.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct ContentQuery {
    /// `true`: `Content-Disposition: attachment` (save) instead of `inline`.
    #[serde(default)]
    pub download: bool,
    /// Any value that changes with the content (its checksum, `write_date`):
    /// the response may then be cached for a year.
    pub unique: Option<String>,
    /// Char field of the record holding the file name of a binary field.
    pub filename_field: Option<String>,
    /// Token of a shared attachment, read without a session.
    pub access_token: Option<String>,
}
