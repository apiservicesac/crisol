use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub(crate) struct ContentQuery {
    #[serde(default)]
    pub download: bool,
    pub unique: Option<String>,
    pub filename_field: Option<String>,
    pub access_token: Option<String>,
}
