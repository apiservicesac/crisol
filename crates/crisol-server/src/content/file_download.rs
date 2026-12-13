use axum::body::Body;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use crisol_hooks::RouteFile;

use super::{ContentDisposition, ContentResponse};
use crate::ApiError;

pub(crate) struct FileDownload;

impl FileDownload {
    pub(crate) fn response(file: RouteFile) -> Result<Response, ApiError> {
        let disposition = if file.download {
            ContentDisposition::ATTACHMENT
        } else {
            ContentDisposition::INLINE
        };
        let mut response = (StatusCode::OK, Body::from(file.content)).into_response();
        let headers = response.headers_mut();
        for (name, value) in [
            (header::CONTENT_TYPE, file.mimetype),
            (
                header::CONTENT_DISPOSITION,
                ContentDisposition::header(disposition, &file.file_name),
            ),
            (header::CACHE_CONTROL, "no-store".to_owned()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
            (
                header::CONTENT_SECURITY_POLICY,
                ContentResponse::SANDBOX_POLICY.to_owned(),
            ),
        ] {
            let value = HeaderValue::from_str(&value).map_err(|_| {
                ApiError::internal(format!(
                    "the {name} header of `{}` is invalid",
                    file.file_name
                ))
            })?;
            headers.insert(name, value);
        }
        Ok(response)
    }
}
