use axum::Json;
use axum::extract::{Path, Query, State};
use crisol_loader::ViewArchService;
use std::collections::HashMap;

use crisol_core::typed::Selection;
use crisol_core::{ExternalIdentifier, SelectionOption};
use crisol_orm::{Environment, ModelSchema, Operation, SelectionResolver, ViewType};
use crisol_views::XmlElement;
use serde_json::{Value as JsonValue, json};

use crate::request_scope::RequestScope;
use crate::requests::ViewQuery;
use crate::responses::FieldMetadata;
use crate::views::{
    ActionReferences, ArchAccessFilter, ArchJsonConverter, DefaultViewBuilder, ViewLocator,
};
use crate::{ApiError, ApiResult, ServerState};

pub(crate) struct MetadataEndpoints;

impl MetadataEndpoints {
    pub(crate) async fn fields(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Path(model): Path<String>,
    ) -> ApiResult {
        scope.ensure(&model, &Operation::Read).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let field_access = scope.environment.field_access(&model).await?;
        let labels = state
            .field_labels
            .labels(&mut scope.environment, schema)
            .await?;
        let dynamic = scope
            .environment
            .as_superuser(async |environment| Self::dynamic_selections(environment, schema).await)
            .await;
        let digits = scope.environment.field_digits(&model).await?;
        let body =
            FieldMetadata::describe(schema, &labels, &dynamic?, &digits, field_access.as_deref());
        scope.commit().await?;
        Ok(Json(body))
    }

    async fn dynamic_selections(
        environment: &mut Environment,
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
                .options(environment, schema.name(), &field.name)
                .await?;
            options.insert(field.name.clone(), resolved);
        }
        Ok(options)
    }

    pub(crate) fn served_view_types() -> impl Iterator<Item = ViewType> {
        ViewType::VARIANTS
            .iter()
            .copied()
            .filter(|view_type| *view_type != ViewType::Qweb)
    }

    pub(crate) async fn view(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Path((model, view_type)): Path<(String, String)>,
        Query(query): Query<ViewQuery>,
    ) -> ApiResult {
        scope.ensure(&model, &Operation::Read).await?;
        let view_type = ViewType::parse(&view_type)
            .filter(|view_type| Self::served_view_types().any(|served| served == *view_type))
            .ok_or_else(|| ApiError::not_found(format!("unknown view type `{view_type}`")))?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let located = scope
            .environment
            .as_superuser(async |environment| {
                Self::locate(environment, &model, view_type, query.view.as_deref()).await
            })
            .await;
        let (xml_id, mut arch) = match located? {
            Some((xml_id, arch)) => (json!(xml_id), arch),
            None => (
                JsonValue::Null,
                DefaultViewBuilder::build(schema, view_type),
            ),
        };
        ArchAccessFilter::apply(&mut scope, &model, &mut arch).await?;
        for processor in registry.view_processors() {
            processor
                .process(&mut scope.environment, &model, view_type, &mut arch)
                .await?;
        }
        ActionReferences::resolve(&mut scope, &mut arch).await?;
        let body = json!({ "xml_id": xml_id, "arch": ArchJsonConverter::convert(&arch) });
        scope.commit().await?;
        Ok(Json(body))
    }

    async fn locate(
        environment: &mut Environment,
        model: &str,
        view_type: ViewType,
        named: Option<&str>,
    ) -> Result<Option<(ExternalIdentifier, XmlElement)>, ApiError> {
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
