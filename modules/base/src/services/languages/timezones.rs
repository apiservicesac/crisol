use serde_json::Value as Json;

/// The IANA timezones contacts and users choose from, in Odoo's order: by
/// name, the POSIX `Etc/*` zones last (Odoo's `_tz_get`).
pub struct Timezones;

impl Timezones {
    /// One zone name per line.
    pub const NAMES: &'static str = include_str!("../../../data/timezones.txt");

    /// The zones as selection options, `[[zone, zone], ...]`.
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
