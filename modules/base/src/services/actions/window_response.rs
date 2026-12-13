use serde_json::{Value as Json, json};

use super::ActionResponse;

#[derive(Debug, Clone, PartialEq)]
pub struct WindowResponse {
    model: String,
    target: &'static str,
    record_id: Option<i64>,
    name: Option<String>,
    view: Option<String>,
    context: Option<Json>,
}

impl WindowResponse {
    pub const DIALOG_TARGET: &'static str = "new";
    pub const CURRENT_TARGET: &'static str = "current";
    pub const FORM_VIEW: &'static str = "form";

    pub fn dialog(model: &str) -> Self {
        Self::new(model, Self::DIALOG_TARGET)
    }

    pub fn current(model: &str) -> Self {
        Self::new(model, Self::CURRENT_TARGET)
    }

    fn new(model: &str, target: &'static str) -> Self {
        Self {
            model: model.to_string(),
            target,
            record_id: None,
            name: None,
            view: None,
            context: None,
        }
    }

    pub fn record(mut self, record_id: Option<i64>) -> Self {
        self.record_id = record_id;
        self
    }

    pub fn name(mut self, name: &str) -> Self {
        self.name = Some(name.to_string());
        self
    }

    pub fn view(mut self, view: &str) -> Self {
        self.view = Some(view.to_string());
        self
    }

    pub fn context(mut self, context: Json) -> Self {
        self.context = Some(context);
        self
    }

    pub fn to_json(&self) -> Json {
        let view = self
            .view
            .as_ref()
            .map_or(Json::Bool(false), |view| json!(view));
        let mut action = json!({
            "type": ActionResponse::WINDOW_TYPE,
            "res_model": self.model,
            "target": self.target,
            "views": [[view, Self::FORM_VIEW]],
        });
        if let Some(record_id) = self.record_id {
            action["res_id"] = json!(record_id);
        }
        if let Some(name) = &self.name {
            action["name"] = json!(name);
        }
        if let Some(context) = &self.context {
            action["context"] = context.clone();
        }
        action
    }
}

impl From<WindowResponse> for ActionResponse {
    fn from(window: WindowResponse) -> Self {
        Self::Window(window)
    }
}
