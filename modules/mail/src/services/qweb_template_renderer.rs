use crisol_core::Value;
use crisol_module_base::services::{QwebRendering, QwebValueConverter};
use crisol_orm::{Environment, OrmError};
use crisol_qweb::{QwebRecords, QwebScope, QwebValue};
use serde_json::Value as Json;

pub struct QwebTemplateRenderer;

impl QwebTemplateRenderer {
    pub const BODY: &'static str = "mail.template body";

    pub async fn render(
        environment: &mut Environment,
        text: &str,
        model: &str,
        res_id: i64,
        context: &Json,
        escape: bool,
    ) -> Result<String, OrmError> {
        let scope = QwebScope::new()
            .with(
                "object",
                QwebValue::Records(QwebRecords::new(model, vec![res_id])),
            )
            .with(
                "ctx",
                QwebValueConverter::plain(Value::Json(match context {
                    Json::Object(_) => context.clone(),
                    _ => Json::Object(serde_json::Map::new()),
                })),
            );
        match escape {
            true => QwebRendering::render_fragment(environment, Self::BODY, text, scope).await,
            false => QwebRendering::render_inline(environment, text, scope).await,
        }
    }
}
