use serde_json::Value as Json;

pub struct Timezones;

impl Timezones {
    pub const NAMES: &'static str = include_str!("../../../data/timezones.txt");

    pub fn options() -> Json {
        Json::Array(
            Self::NAMES
                .lines()
                .filter(|name| !name.is_empty())
                .map(|name| serde_json::json!([name, name]))
                .collect(),
        )
    }
}
