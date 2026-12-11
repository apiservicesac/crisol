use serde_json::Value;

/// Makes an answer comparable from one run to the next: what changes with
/// the clock is replaced by a placeholder.
pub(crate) struct SnapshotMask;

impl SnapshotMask {
    const DATETIME: &'static str = "<datetime>";

    pub(crate) fn apply(value: Value) -> Value {
        match value {
            Value::Object(map) => Value::Object(
                map.into_iter()
                    .map(|(key, item)| (key, Self::apply(item)))
                    .collect(),
            ),
            Value::Array(items) => Value::Array(items.into_iter().map(Self::apply).collect()),
            Value::String(text) if Self::is_datetime(&text) => Value::from(Self::DATETIME),
            other => other,
        }
    }

    /// `2026-12-11 10:20:30` or `2026-12-11T10:20:30…`.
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
