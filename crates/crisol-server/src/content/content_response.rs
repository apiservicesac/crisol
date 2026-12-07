use axum::body::Body;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use crisol_transport::MimeSniffer;

use super::ContentDisposition;

/// A file served by the content and image endpoints: its type, an ETag (the
/// content checksum) honouring `If-None-Match`, cache headers, and the
/// protections for contents a browser could run.
pub(crate) struct ContentResponse {
    pub content: Vec<u8>,
    pub mimetype: String,
    /// Strong validator of the bytes, without quotes (a checksum).
    pub etag: String,
    pub file_name: String,
    pub download: bool,
    /// The URL changes with the content (`unique`): cache it for a year.
    pub immutable: bool,
}

impl ContentResponse {
    pub(crate) const IMMUTABLE_CACHE: &'static str = "private, max-age=31536000, immutable";
    pub(crate) const REVALIDATED_CACHE: &'static str = "private, no-cache";
    /// Nothing a served file contains may run or load anything.
    pub(crate) const SANDBOX_POLICY: &'static str =
        "default-src 'none'; style-src 'unsafe-inline'; sandbox";

    pub(crate) fn respond(self, request_headers: &HeaderMap) -> Response {
        let etag = format!("\"{}\"", self.etag);
        let cache = if self.immutable {
            Self::IMMUTABLE_CACHE
        } else {
            Self::REVALIDATED_CACHE
        };
        let mut headers = HeaderMap::new();
        Self::insert(&mut headers, header::ETAG, &etag);
        Self::insert(&mut headers, header::CACHE_CONTROL, cache);
        if Self::matches(request_headers, &etag) {
            return (StatusCode::NOT_MODIFIED, headers).into_response();
        }
        let active = MimeSniffer::runs_in_browser(&self.mimetype);
        let disposition = if self.download || active {
            ContentDisposition::ATTACHMENT
        } else {
            ContentDisposition::INLINE
        };
        Self::insert(&mut headers, header::CONTENT_TYPE, &self.mimetype);
        Self::insert(
            &mut headers,
            header::CONTENT_DISPOSITION,
            &ContentDisposition::header(disposition, &self.file_name),
        );
        Self::insert(&mut headers, header::X_CONTENT_TYPE_OPTIONS, "nosniff");
        Self::insert(
            &mut headers,
            header::CONTENT_SECURITY_POLICY,
            Self::SANDBOX_POLICY,
        );
        (StatusCode::OK, headers, Body::from(self.content)).into_response()
    }

    /// `If-None-Match` lists the ETag (or is `*`).
    fn matches(request_headers: &HeaderMap, etag: &str) -> bool {
        request_headers
            .get_all(header::IF_NONE_MATCH)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(','))
            .map(|candidate| candidate.trim().trim_start_matches("W/"))
            .any(|candidate| candidate == etag || candidate == "*")
    }

    fn insert(headers: &mut HeaderMap, name: header::HeaderName, value: &str) {
        if let Ok(value) = HeaderValue::from_str(value) {
            headers.insert(name, value);
        }
    }
}
