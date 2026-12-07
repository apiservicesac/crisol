use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use crisol_core::{ContentHash, FieldDefinition, FieldKind, Value};
use crisol_orm::{ModelSchema, OrmError};
use crisol_transport::ImageProcessor;

use crate::content::{AvatarPlaceholder, ContentResponse, RecordFieldContent};
use crate::request_scope::RequestScope;
use crate::requests::ContentQuery;
use crate::{ApiError, ServerState};

/// `GET /api/v1/image/{model}/{id}/{field}[/{size}]`: an image field of a
/// record, like Odoo's `/web/image`. With a size, the resized copy of that
/// size is served (`image_1920` at 128 serves `image_128`), or the image is
/// scaled on the fly when the model keeps none. A record without image gets
/// a generated avatar with its initial.
pub(crate) struct ImageEndpoints;

impl ImageEndpoints {
    pub(crate) const SIZES: [u32; 5] = [128, 256, 512, 1024, 1920];
    const PLACEHOLDER_FIELDS: [&'static str; 1] = [ModelSchema::CREATE_DATE];

    pub(crate) async fn original(
        State(state): State<ServerState>,
        Path((model, id, field_name)): Path<(String, i64, String)>,
        Query(query): Query<ContentQuery>,
        headers: HeaderMap,
    ) -> Result<Response, ApiError> {
        Self::serve(state, model, id, field_name, None, query, headers).await
    }

    pub(crate) async fn sized(
        State(state): State<ServerState>,
        Path((model, id, field_name, size)): Path<(String, i64, String, u32)>,
        Query(query): Query<ContentQuery>,
        headers: HeaderMap,
    ) -> Result<Response, ApiError> {
        if !Self::SIZES.contains(&size) {
            return Err(ApiError::bad_request(format!(
                "image sizes are {:?}",
                Self::SIZES
            )));
        }
        Self::serve(state, model, id, field_name, Some(size), query, headers).await
    }

    async fn serve(
        state: ServerState,
        model: String,
        id: i64,
        field_name: String,
        size: Option<u32>,
        query: ContentQuery,
        headers: HeaderMap,
    ) -> Result<Response, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let requested = RecordFieldContent::field(schema, &field_name)?;
        if !matches!(requested.kind, FieldKind::Image { .. }) {
            return Err(ApiError::not_found(format!(
                "`{model}.{field_name}` is not an image"
            )));
        }
        let stored = size.and_then(|size| Self::stored_copy(schema, requested, size));
        let field = stored.unwrap_or(requested);
        let placeholder_fields: Vec<&str> = Self::PLACEHOLDER_FIELDS
            .into_iter()
            .chain(
                schema
                    .has_field(ModelSchema::NAME)
                    .then_some(ModelSchema::NAME),
            )
            .collect();
        let record =
            RecordFieldContent::read(&mut scope, schema, id, field, &placeholder_fields).await?;
        let Some(reference) = record.reference else {
            let own_name = record
                .values
                .get(ModelSchema::NAME)
                .and_then(Value::as_text)
                .filter(|name| !name.is_empty())
                .map(str::to_owned);
            let name = match own_name {
                Some(name) => name,
                None => scope
                    .environment
                    .display_names(&model, &[id])
                    .await?
                    .remove(&id)
                    .unwrap_or_default(),
            };
            scope.commit().await?;
            let seed = record
                .values
                .get(ModelSchema::CREATE_DATE)
                .map(|created| created.to_json().to_string())
                .unwrap_or_default();
            let content = AvatarPlaceholder::svg(&name, &seed);
            return Ok(ContentResponse {
                etag: ContentHash::of(&content),
                content,
                mimetype: AvatarPlaceholder::MIMETYPE.to_owned(),
                file_name: format!("{field_name}.svg"),
                download: false,
                immutable: query.unique.is_some(),
            }
            .respond(&headers));
        };
        scope.commit().await?;
        let original = state.attachment_store.load(&reference).await?;
        let resize = size.filter(|_| stored.is_none());
        let bounds = resize.map(|size| vec![(size, size)]).unwrap_or_default();
        let (mimetype, mut copies) = ImageProcessor::fit_many(original.clone(), bounds)
            .await
            .map_err(OrmError::from)?;
        let (content, etag) = match (resize, copies.pop()) {
            (Some(size), Some(copy)) => (copy, format!("{reference}-{size}")),
            _ => (original, reference),
        };
        Ok(ContentResponse {
            content,
            mimetype: mimetype.to_owned(),
            etag,
            file_name: format!("{field_name}.{}", Self::extension(mimetype)),
            download: query.download,
            immutable: query.unique.is_some(),
        }
        .respond(&headers))
    }

    /// The image field of the model holding `field` at `size`: one of the
    /// copies resized from the same source (by its bound), or the field
    /// named like it with the size (`image_1920` → `image_128`).
    fn stored_copy<'a>(
        schema: &'a ModelSchema,
        field: &FieldDefinition,
        size: u32,
    ) -> Option<&'a FieldDefinition> {
        let source = field.resized_from.as_deref().unwrap_or(&field.name);
        let resized = schema.fields().iter().find(|candidate| {
            let family =
                candidate.name == source || candidate.resized_from.as_deref() == Some(source);
            family
                && matches!(candidate.kind, FieldKind::Image { max_width, max_height, .. }
                    if max_width.max(max_height) == size)
        });
        resized.or_else(|| {
            let (stem, digits) = field.name.rsplit_once('_')?;
            digits.parse::<u32>().ok()?;
            schema
                .field(&format!("{stem}_{size}"))
                .ok()
                .filter(|candidate| matches!(candidate.kind, FieldKind::Image { .. }))
        })
    }

    fn extension(mimetype: &str) -> &str {
        mimetype.rsplit('/').next().unwrap_or("img")
    }
}
