use serde_json::Value as Json;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportOptions {
    pub separator: u8,
    pub quoting: u8,
    pub has_headers: bool,
}

impl ImportOptions {
    pub const DEFAULT_SEPARATOR: u8 = b',';
    pub const DEFAULT_QUOTING: u8 = b'"';

    pub fn from_json(options: Option<&Json>) -> Self {
        let byte = |key: &str, fallback: u8| {
            options
                .and_then(|options| options.get(key))
                .and_then(Json::as_str)
                .and_then(|text| text.bytes().next())
                .unwrap_or(fallback)
        };
        Self {
            separator: byte("separator", Self::DEFAULT_SEPARATOR),
            quoting: byte("quoting", Self::DEFAULT_QUOTING),
            has_headers: options
                .and_then(|options| options.get("has_headers"))
                .and_then(Json::as_bool)
                .unwrap_or(true),
        }
    }
}
