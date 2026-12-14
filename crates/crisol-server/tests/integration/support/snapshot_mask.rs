use serde_json::Value;

pub(crate) struct SnapshotMask;

impl SnapshotMask {
    const DATETIME: &'static str = "<datetime>";
    const METADATA_VERSION_KEY: &'static str = "metadata_version";
    const METADATA_VERSION: &'static str = "<metadata version>";

    pub(crate) fn apply(value: Value) -> Value {
        match value {
            Value::Object(map) => Value::Object(
                map.into_iter()
                    .map(|(key, item)| match key.as_str() {
                        Self::METADATA_VERSION_KEY => (key, Value::from(Self::METADATA_VERSION)),
                        _ => (key, Self::apply(item)),
                    })
                    .collect(),
            ),
            Value::Array(items) => Value::Array(items.into_iter().map(Self::apply).collect()),
            Value::String(text) if Self::is_datetime(&text) => Value::from(Self::DATETIME),
            other => other,
        }
    }

    fn is_datetime(text: &str) -> bool {
        let bytes = text.as_bytes();
        bytes.len() >= 19
            && [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18]
                .iter()
                .all(|index| bytes[*index].is_ascii_digit())
            && bytes[4] == b'-'
            && bytes[7] == b'-'
            && (bytes[10] == b' ' || bytes[10] == b'T')
            && bytes[13] == b':'
            && bytes[16] == b':'
    }
}
