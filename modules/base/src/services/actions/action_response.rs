use serde_json::{Value as Json, json};

use super::{DisplayNotification, UrlResponse, WindowResponse};
use crate::models::WindowAction;

#[derive(Debug, Clone, PartialEq)]
pub enum ActionResponse {
    CloseWindow,
    Reload,
    Notification(DisplayNotification),
    Window(WindowResponse),
    Url(UrlResponse),
    Client { tag: &'static str, params: Json },
}

impl ActionResponse {
    pub const WINDOW_TYPE: &'static str = WindowAction::NAME;
    pub const CLIENT_TYPE: &'static str = "ir.actions.client";
    pub const CLOSE_TYPE: &'static str = "ir.actions.act_window_close";
    pub const RELOAD_TAG: &'static str = "reload";
    pub const NOTIFICATION_TAG: &'static str = "display_notification";

    pub fn to_json(&self) -> Json {
        match self {
            Self::CloseWindow => json!({ "type": Self::CLOSE_TYPE }),
            Self::Reload => json!({ "type": Self::CLIENT_TYPE, "tag": Self::RELOAD_TAG }),
            Self::Notification(notification) => json!({
                "type": Self::CLIENT_TYPE,
                "tag": Self::NOTIFICATION_TAG,
                "params": notification.to_json(),
            }),
            Self::Window(window) => window.to_json(),
            Self::Url(url) => url.to_json(),
            Self::Client { tag, params } => {
                json!({ "type": Self::CLIENT_TYPE, "tag": tag, "params": params })
            }
        }
    }
}

impl From<ActionResponse> for Json {
    fn from(response: ActionResponse) -> Self {
        response.to_json()
    }
}
