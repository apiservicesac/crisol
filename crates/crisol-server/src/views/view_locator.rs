use crisol_core::{Domain, ExternalIdentifier, Order, Value};
use crisol_loader::View;
use crisol_orm::{Environment, ExternalIdentifierStore, SearchOptions, ViewType};
use serde_json::json;

use crate::ApiError;

pub(crate) struct ViewLocator;

impl ViewLocator {
    pub(crate) async fn named(
        environment: &mut Environment,
        model: &str,
        view_type: ViewType,
        xml_id: &str,
    ) -> Result<Option<ExternalIdentifier>, ApiError> {
        let identifier = ExternalIdentifier::parse_in(xml_id, "base")
            .map_err(|_| ApiError::not_found(format!("unknown view `{xml_id}`")))?;
        let Some(found) = ExternalIdentifierStore::lookup(environment, &identifier).await? else {
            return Ok(None);
        };
        if found.model != View::NAME {
            return Ok(None);
        }
        let views = environment
            .browse(View::NAME, vec![found.res_id])
            .read(environment, &["model", "inherit_id", "type"])
            .await?;
        let matches = views.first().is_some_and(|view| {
            view.get("model").and_then(Value::as_text) == Some(model)
                && view.get("inherit_id").is_none_or(Value::is_null)
                && view.get("type").and_then(Value::as_text) == Some(view_type.code())
        });
        Ok(matches.then_some(identifier))
    }

    pub(crate) async fn primary(
        environment: &mut Environment,
        model: &str,
        view_type: ViewType,
    ) -> Result<Option<ExternalIdentifier>, ApiError> {
        let domain = Domain::equal("model", json!(model))
            .and(Domain::equal("inherit_id", json!(false)))
            .and(Domain::equal("type", json!(view_type)));
        let options = SearchOptions::new()
            .order(Order::by("priority").then_by("id"))
            .limit(1);
        let views = environment.search(View::NAME, &domain, &options).await?;
        let Some(view_id) = views.ids().first().copied() else {
            return Ok(None);
        };
        let mut identifiers =
            ExternalIdentifierStore::identifiers_of(environment, View::NAME, &[view_id]).await?;
        Ok(identifiers.remove(&view_id))
    }
}
