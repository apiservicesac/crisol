use crisol_orm::Environment;
use serde_json::Value as Json;

use super::RenderFuture;

/// Renders the texts of `mail.template` for one record. Every template goes
/// through this interface (`TemplateMailer::renderer`), so the QWeb engine
/// of the reports phase replaces `PlaceholderRenderer` in one place.
pub trait TemplateRenderer: Send + Sync {
    /// `text` rendered for the record `res_id` of `model` (`object`) and the
    /// values of `context` (`ctx`); with `escape`, inserted values are made
    /// safe inside HTML.
    fn render<'a>(
        &'a self,
        environment: &'a mut Environment,
        text: &'a str,
        model: &'a str,
        res_id: i64,
        context: &'a Json,
        escape: bool,
    ) -> RenderFuture<'a>;
}
