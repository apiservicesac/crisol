use std::path::PathBuf;

use serde_json::{Value, json};

use super::{ApiAnswer, SnapshotMask};

/// A frozen answer of the API: `snapshots/<endpoint>/<case>.json` holds the
/// request, the status and the body (masked by `SnapshotMask`). An answer
/// that differs fails the test; `make snapshots` rewrites the files, for a
/// deliberate change of the API only.
pub(crate) struct JsonSnapshot;

impl JsonSnapshot {
    pub(crate) const UPDATE_VARIABLE: &'static str = "CRISOL_UPDATE_SNAPSHOTS";
    const FOLDER: &'static str = "tests/integration/snapshots";

    pub(crate) fn assert(endpoint: &str, case: &str, request: &str, answer: &ApiAnswer) {
        let taken = json!({
            "request": request,
            "status": answer.status.as_u16(),
            "body": SnapshotMask::apply(Self::body(answer)),
        });
        let file = Self::file(endpoint, case);
        if std::env::var(Self::UPDATE_VARIABLE).is_ok_and(|value| value == "1") {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            let content = serde_json::to_string_pretty(&taken).unwrap() + "\n";
            std::fs::write(&file, content).unwrap();
            return;
        }
        let Ok(content) = std::fs::read_to_string(&file) else {
            panic!(
                "no snapshot {}: take it with `make snapshots`",
                file.display()
            );
        };
        let frozen: Value = serde_json::from_str(&content).unwrap();
        if let Some(difference) = Self::first_difference(&frozen, &taken, "") {
            panic!(
                "{request} no longer answers as {}: {difference}\n\
                 If the change is deliberate, run `make snapshots` and say why in the commit.",
                file.display()
            );
        }
    }

    /// The JSON body, or the text of another (a printed HTML report).
    fn body(answer: &ApiAnswer) -> Value {
        match serde_json::from_slice(&answer.body) {
            Ok(json) => json,
            Err(_) if answer.body.is_empty() => Value::Null,
            Err(_) => Value::from(String::from_utf8_lossy(&answer.body).into_owned()),
        }
    }

    fn file(endpoint: &str, case: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(Self::FOLDER)
            .join(endpoint)
            .join(format!("{case}.json"))
    }

    /// Where the two values first differ, as a JSON pointer with both sides.
    fn first_difference(frozen: &Value, taken: &Value, pointer: &str) -> Option<String> {
        match (frozen, taken) {
            (Value::Object(frozen_map), Value::Object(taken_map)) => {
                frozen_map.keys().chain(taken_map.keys()).find_map(|key| {
                    Self::first_difference(
                        frozen_map.get(key).unwrap_or(&Value::Null),
                        taken_map.get(key).unwrap_or(&Value::Null),
                        &format!("{pointer}/{key}"),
                    )
                    .or_else(|| {
                        (frozen_map.contains_key(key) != taken_map.contains_key(key))
                            .then(|| format!("{pointer}/{key} is only on one side"))
                    })
                })
            }
            (Value::Array(frozen_items), Value::Array(taken_items)) => frozen_items
                .iter()
                .zip(taken_items)
                .enumerate()
                .find_map(|(index, (frozen_item, taken_item))| {
                    Self::first_difference(frozen_item, taken_item, &format!("{pointer}/{index}"))
                })
                .or_else(|| {
                    (frozen_items.len() != taken_items.len()).then(|| {
                        format!(
                            "{pointer} has {} items instead of {}",
                            taken_items.len(),
                            frozen_items.len()
                        )
                    })
                }),
            _ if frozen == taken => None,
            _ => Some(format!("{pointer} was {frozen}, is {taken}")),
        }
    }
}
