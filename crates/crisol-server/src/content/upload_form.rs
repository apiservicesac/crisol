use std::collections::HashMap;

use axum::extract::Multipart;

use super::UploadedFile;
use crate::ApiError;

/// A multipart form: its text fields and its files (parts named `file`),
/// each file at most `max_bytes`.
pub(crate) struct UploadForm {
    pub fields: HashMap<String, String>,
    pub files: Vec<UploadedFile>,
}

impl UploadForm {
    pub(crate) const FILE_PART: &'static str = "file";
    /// Text fields are small: anything longer is refused.
    pub(crate) const MAX_FIELD_BYTES: usize = 4096;

    pub(crate) async fn read(mut multipart: Multipart, max_bytes: usize) -> Result<Self, ApiError> {
        let mut form = Self {
            fields: HashMap::new(),
            files: Vec::new(),
        };
        while let Some(mut part) = multipart.next_field().await.map_err(Self::malformed)? {
            let part_name = part.name().unwrap_or_default().to_owned();
            let file_name = part.file_name().map(Self::base_name);
            let limit = if file_name.is_some() {
                max_bytes
            } else {
                Self::MAX_FIELD_BYTES
            };
            let mut content = Vec::new();
            while let Some(chunk) = part.chunk().await.map_err(Self::malformed)? {
                if content.len() + chunk.len() > limit {
                    return Err(ApiError::payload_too_large(format!(
                        "`{part_name}` is larger than {limit} bytes"
                    )));
                }
                content.extend_from_slice(&chunk);
            }
            match file_name {
                Some(name) if part_name == Self::FILE_PART => {
                    form.files.push(UploadedFile { name, content })
                }
                Some(_) => {
                    return Err(ApiError::bad_request(format!(
                        "files are sent in parts named `{}`",
                        Self::FILE_PART
                    )));
                }
                None => {
                    let text = String::from_utf8(content)
                        .map_err(|_| ApiError::bad_request(format!("`{part_name}` is not text")))?;
                    form.fields.insert(part_name, text);
                }
            }
        }
        Ok(form)
    }

    pub(crate) fn field(&self, name: &str) -> Option<&str> {
        self.fields
            .get(name)
            .map(String::as_str)
            .filter(|value| !value.is_empty())
    }

    /// `C:\fakepath\report.pdf` → `report.pdf`; an empty name becomes `file`.
    fn base_name(name: &str) -> String {
        let base = name.rsplit(['/', '\\']).next().unwrap_or_default().trim();
        if base.is_empty() {
            Self::FILE_PART.to_owned()
        } else {
            base.to_owned()
        }
    }

    fn malformed(error: axum::extract::multipart::MultipartError) -> ApiError {
        if error.status() == axum::http::StatusCode::PAYLOAD_TOO_LARGE {
            ApiError::payload_too_large(error.body_text())
        } else {
            ApiError::bad_request(error.body_text())
        }
    }
}
