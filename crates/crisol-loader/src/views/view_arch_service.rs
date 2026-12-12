use crisol_core::{Domain, ExternalIdentifier, Value};
use crisol_orm::{Environment, ExternalIdentifierStore, SearchOptions};
use crisol_views::{
    ViewDefinition, ViewExpressionCompiler, ViewResolver, XmlDocumentParser, XmlElement,
};
use serde_json::json;

use crate::LoaderError;

pub struct ViewArchService;

impl ViewArchService {
    pub const VIEW_MODEL: &'static str = "ir.ui.view";

    pub async fn resolve(
        environment: &mut Environment,
        xml_id: &str,
    ) -> Result<XmlElement, LoaderError> {
        let identifier = ExternalIdentifier::parse(xml_id)?;
        let unknown = || LoaderError::UnknownExternalIdentifier(identifier.to_string());
        let view_id = environment
            .reference_optional(&identifier.to_string())
            .await?
            .ok_or_else(unknown)?;
        let view = environment
            .browse(Self::VIEW_MODEL, vec![view_id])
            .read(environment, &["model"])
            .await?;
        let model = view
            .first()
            .ok_or_else(unknown)?
            .get("model")
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned();
        let domain = Domain::equal("model", json!(model));
        let views = environment
            .search_read(
                Self::VIEW_MODEL,
                &domain,
                &["inherit_id", "priority", "arch_db"],
                &SearchOptions::new().order("id"),
            )
            .await?;
        let ids: Vec<i64> = views
            .iter()
            .filter_map(|row| row.get("id").and_then(Value::as_integer))
            .collect();
        let names =
            ExternalIdentifierStore::identifiers_of(environment, Self::VIEW_MODEL, &ids).await?;
        let name_of = |id: i64| {
            names
                .get(&id)
                .map_or_else(|| format!("__view_{id}"), ToString::to_string)
        };
        let mut definitions = Vec::with_capacity(views.len());
        for (load_order, row) in views.iter().enumerate() {
            let id = row
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let arch = row
                .get("arch_db")
                .and_then(Value::as_text)
                .unwrap_or_default();
            definitions.push(ViewDefinition {
                xml_id: name_of(id),
                model: model.clone(),
                inherit_id: row
                    .get("inherit_id")
                    .and_then(Value::as_integer)
                    .map(name_of),
                priority: row
                    .get("priority")
                    .and_then(Value::as_integer)
                    .unwrap_or_default() as i32,
                load_order,
                arch: XmlDocumentParser::parse(arch)?,
            });
        }
        let resolved = ViewResolver::new(definitions).resolve(&identifier.to_string())?;
        Ok(ViewExpressionCompiler::compile_arch(&resolved)?)
    }
}
