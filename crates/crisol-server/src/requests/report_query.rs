use serde::Deserialize;

use crate::ApiError;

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
