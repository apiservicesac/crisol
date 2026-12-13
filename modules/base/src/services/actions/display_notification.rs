use serde_json::{Value as Json, json};

use super::NotificationKind;

#[derive(Debug, Clone, PartialEq)]
pub struct DisplayNotification {
    kind: NotificationKind,
    message: String,
}

impl DisplayNotification {
    pub fn new(kind: NotificationKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn success(message: impl Into<String>) -> Self {
        Self::new(NotificationKind::Success, message)
    }

    pub fn warning(message: impl Into<String>) -> Self {
        Self::new(NotificationKind::Warning, message)
    }

    pub fn info(message: impl Into<String>) -> Self {
        Self::new(NotificationKind::Info, message)
    }

    pub fn to_json(&self) -> Json {
        json!({ "type": self.kind.as_str(), "message": self.message, "sticky": false })
    }
}
