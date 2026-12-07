use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use crisol_loader::ViewArchService;
use std::collections::HashMap;

use crisol_core::SelectionOption;
use crisol_orm::{Environment, ModelSchema, Operation, SelectionResolver};
use crisol_views::XmlElement;
use serde_json::{Value as JsonValue, json};

use crate::request_scope::RequestScope;
use crate::requests::ViewQuery;
use crate::responses::FieldMetadata;
use crate::views::{
    ActionReferences, AddressFormatArranger, ArchAccessFilter, ArchJsonConverter,
    DefaultViewBuilder, VatLabelApplier, ViewLocator,
};
use crate::{ApiError, ServerState};

/// Field descriptions and resolved views of a model.
pub(crate) struct MetadataEndpoints;

impl MetadataEndpoints {
    pub(crate) const FORM: &'static str = "form";

    pub(crate) async fn fields(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        scope.ensure(&model, Operation::READ).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let field_access = scope.environment.field_access(&model).await?;
        let labels = state
            .field_labels
            .labels(&mut scope.environment, schema)
            .await?;
        let language = scope.user.language.clone();
        let dynamic = scope
            .environment
            .as_superuser(async |environment| {
                Self::dynamic_selections(environment, &language, &state, schema).await
            })
            .await;
        let body = FieldMetadata::describe(schema, &labels, &dynamic?, field_access.as_deref());
        scope.commit().await?;
        Ok(Json(body))
    }

    /// The options of the selections a method answers, by field name; a
    /// label a module declares as a server message comes in the user's
    /// language.
    async fn dynamic_selections(
        environment: &mut Environment,
        language: &str,
        state: &ServerState,
        schema: &ModelSchema,
    ) -> Result<HashMap<String, Vec<SelectionOption>>, ApiError> {
        let mut resolver = SelectionResolver::new();
        let mut options = HashMap::new();
        for field in schema
            .fields()
            .iter()
            .filter(|field| field.selection_method.is_some())
        {
            let resolved = resolver
                .options(environment, &schema.name, &field.name)
                .await?;
            let translated = resolved
                .into_iter()
                .map(|option| SelectionOption {
                    label: state.translations.message(&option.label, language),
                    ..option
                })
                .collect();
            options.insert(field.name.clone(), translated);
        }
        Ok(options)
    }

    pub(crate) async fn view(
        State(state): State<ServerState>,
        Path((model, view_type)): Path<(String, String)>,
        Query(query): Query<ViewQuery>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        scope.ensure(&model, Operation::READ).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let located = scope
            .environment
            .as_superuser(async |environment| {
                Self::locate(environment, &model, &view_type, query.view.as_deref()).await
            })
            .await;
        let (xml_id, mut arch) = match located? {
            Some((xml_id, arch)) => (JsonValue::String(xml_id), arch),
            None => (
                JsonValue::Null,
                DefaultViewBuilder::build(schema, &view_type),
            ),
        };
        ArchAccessFilter::apply(&mut scope, &model, &mut arch).await?;
        if view_type == Self::FORM {
            AddressFormatArranger::apply(&mut scope.environment, &mut arch).await?;
            VatLabelApplier::apply(&mut scope.environment, &model, &mut arch).await?;
        }
        ActionReferences::resolve(&mut scope, &mut arch).await?;
        let body = json!({ "xml_id": xml_id, "arch": ArchJsonConverter::convert(&arch) });
        scope.commit().await?;
        Ok(Json(body))
    }

    /// The named view or the primary view of a type, with its extensions,
    /// read as the superuser. A name that is not a primary view of the
    /// model and type is not found.
    async fn locate(
        environment: &mut Environment,
        model: &str,
        view_type: &str,
        named: Option<&str>,
    ) -> Result<Option<(String, XmlElement)>, ApiError> {
        let xml_id = match named {
            Some(xml_id) => Some(
                ViewLocator::named(environment, model, view_type, xml_id)
                    .await?
                    .ok_or_else(|| ApiError::not_found(format!("unknown view `{xml_id}`")))?,
            ),
            None => ViewLocator::primary(environment, model, view_type).await?,
        };
        match xml_id {
            Some(xml_id) => {
                let arch = ViewArchService::resolve(environment, &xml_id).await?;
                Ok(Some((xml_id, arch)))
            }
            None => Ok(None),
        }
    }
}
