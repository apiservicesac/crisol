use crisol_core::{DomainParser, Value};
use crisol_loader::{ExternalIdentifier, ExternalIdentifierStore};
use crisol_orm::{Environment, SearchOptions};
use crisol_views::XmlDocumentParser;
use serde_json::json;

use crate::ApiError;

/// Finds the primary view of a type for a model: no `inherit_id`, the
/// lowest priority, root element matching the type.
pub(crate) struct ViewLocator;

impl ViewLocator {
    pub(crate) const VIEW_MODEL: &'static str = "ir.ui.view";
    pub(crate) const VIEW_TYPES: [&'static str; 4] = ["list", "form", "kanban", "search"];

    /// The view named by its external identifier when it is a primary view
    /// of that model and type, as an action's `views` names it.
    pub(crate) async fn named(
        environment: &mut Environment,
        model: &str,
        view_type: &str,
        xml_id: &str,
    ) -> Result<Option<String>, ApiError> {
        let identifier = ExternalIdentifier::parse(xml_id, "base")
            .map_err(|_| ApiError::not_found(format!("unknown view `{xml_id}`")))?;
        let Some((record_model, view_id, _)) =
            ExternalIdentifierStore::lookup(environment, &identifier).await?
        else {
            return Ok(None);
        };
        if record_model != Self::VIEW_MODEL {
            return Ok(None);
        }
        let views = environment
            .browse(Self::VIEW_MODEL, vec![view_id])
            .read(environment, &["model", "inherit_id", "arch_db"])
            .await?;
        let matches = views.first().is_some_and(|view| {
            let root = view
                .get("arch_db")
                .and_then(Value::as_text)
                .and_then(|arch| XmlDocumentParser::parse(arch).ok());
            view.get("model").and_then(Value::as_text) == Some(model)
                && view.get("inherit_id").is_none_or(Value::is_null)
                && root.is_some_and(|root| root.name == view_type)
        });
        Ok(matches.then(|| identifier.to_string()))
    }

    pub(crate) async fn primary(
        environment: &mut Environment,
        model: &str,
        view_type: &str,
    ) -> Result<Option<String>, ApiError> {
        if !Self::VIEW_TYPES.contains(&view_type) {
            return Err(ApiError::not_found(format!(
                "unknown view type `{view_type}`"
            )));
        }
        let domain =
            DomainParser::parse(&json!([["model", "=", model], ["inherit_id", "=", false]]))?;
        let views = environment
            .search_read(
                Self::VIEW_MODEL,
                &domain,
                &["arch_db"],
                &SearchOptions::new().order("priority, id"),
            )
            .await?;
        let matching = views.iter().find_map(|view| {
            let arch = view.get("arch_db").and_then(Value::as_text)?;
            let root = XmlDocumentParser::parse(arch).ok()?;
            (root.name == view_type)
                .then(|| view.get("id").and_then(Value::as_integer))
                .flatten()
        });
        let Some(view_id) = matching else {
            return Ok(None);
        };
        let names =
            ExternalIdentifierStore::names_of(environment, Self::VIEW_MODEL, &[view_id]).await?;
        Ok(names.get(&view_id).cloned())
    }
}
