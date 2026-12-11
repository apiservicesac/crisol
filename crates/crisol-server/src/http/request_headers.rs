use axum::http::HeaderMap;
use axum::http::header::AsHeaderName;

pub(crate) struct RequestHeaders;

impl RequestHeaders {
    pub(crate) fn text<Name: AsHeaderName>(headers: &HeaderMap, name: Name) -> Option<&str> {
        headers.get(name).and_then(|value| value.to_str().ok())
    }

    pub(crate) fn texts<Name: AsHeaderName>(
        headers: &HeaderMap,
        name: Name,
    ) -> impl Iterator<Item = &str> {
        headers
            .get_all(name)
            .iter()
            .filter_map(|value| value.to_str().ok())
    }
}
