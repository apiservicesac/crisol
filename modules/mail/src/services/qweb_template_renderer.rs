use crisol_core::Value;
use crisol_module_base::services::{QwebRendering, QwebValueConverter};
use crisol_orm::{Environment, OrmError};
use crisol_qweb::{QwebRecords, QwebScope, QwebValue};
use serde_json::Value as Json;

use super::{RenderFuture, TemplateRenderer};

/// Renders `mail.template` and `sms.template` texts as Odoo's
/// `mail.render.mixin` does: the body (`escape`) is QWeb over an HTML
/// fragment, the other texts (subject, recipients, language) are
/// `inline_template` (`{{ object.name || 'default' }}`). Templates see
/// `object` (the record) and `ctx` (what the caller gives, a dict), plus
/// `user`, `res_company`, `lang` and `time`.
pub struct QwebTemplateRenderer;

impl QwebTemplateRenderer {
    pub const BODY: &'static str = "mail.template body";

    async fn render_text(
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

impl TemplateRenderer for QwebTemplateRenderer {
    fn render<'a>(
        &'a self,
        environment: &'a mut Environment,
        text: &'a str,
        model: &'a str,
        res_id: i64,
        context: &'a Json,
        escape: bool,
    ) -> RenderFuture<'a> {
        Box::pin(Self::render_text(
            environment,
            text,
            model,
            res_id,
            context,
            escape,
        ))
    }
}
