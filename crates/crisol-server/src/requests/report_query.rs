use serde::Deserialize;

use crate::ApiError;

/// Query string of the report endpoints: the model whose reports to list,
/// the records (`ids=1,2`) and whether to save the file instead of showing it.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct ReportQuery {
    pub model: Option<String>,
    #[serde(default)]
    pub ids: String,
    #[serde(default)]
    pub download: bool,
}

impl ReportQuery {
    pub(crate) fn ids(&self) -> Result<Vec<i64>, ApiError> {
        self.ids
            .split(',')
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(|id| {
                id.parse()
                    .map_err(|_| ApiError::bad_request(format!("`{id}` is not a record id")))
            })
            .collect()
    }
}
