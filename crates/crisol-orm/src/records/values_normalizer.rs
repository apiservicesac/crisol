use std::collections::HashMap;
use std::sync::Arc;

use crisol_core::{ContentHash, CrisolError, FieldDefinition, FieldKind, FieldValues, Value};
use crisol_transport::{ImageProcessor, MimeSniffer, TransportError};

use super::HtmlSanitizer;
use crate::{AttachmentStore, Environment, ModelSchema, OrmError, StoredContent};

/// Rewrites written values into their stored form before they reach SQL:
/// HTML is sanitized and binary content goes to the attachment store, leaving
/// its reference and remembering what `ir.attachment` keeps about it. Images
/// are checked, scaled to their field's bounds and their resized copies
/// (`resized_from`) written along. One normalizer serves every row of a
/// create or write.
pub(crate) struct ValuesNormalizer {
    sanitizer: HtmlSanitizer,
    contents: HashMap<String, StoredContent>,
}

impl ValuesNormalizer {
    pub(crate) fn new() -> Self {
        Self {
            sanitizer: HtmlSanitizer::new(),
            contents: HashMap::new(),
        }
    }

    pub(crate) async fn normalize(
        &mut self,
        environment: &mut Environment,
        schema: &ModelSchema,
        values: &mut FieldValues,
    ) -> Result<(), OrmError> {
        let field_names: Vec<String> = values.field_names().map(str::to_owned).collect();
        for field_name in &field_names {
            let field = schema.field(field_name)?;
            if let Some(source) = &field.resized_from {
                return Err(CrisolError::Validation(format!(
                    "`{}.{field_name}` is a resized copy of `{source}`: write `{source}` instead",
                    schema.name
                ))
                .into());
            }
        }
        for field_name in field_names {
            let field = schema.field(&field_name)?;
            let normalized = match (&field.kind, values.get(&field_name)) {
                (FieldKind::Html, Some(Value::Text(markup))) => {
                    Value::Text(self.sanitizer.sanitize(markup))
                }
                (kind, Some(value)) if kind.is_binary() && !field.is_related_through_path() => {
                    let Some(content) = self.content_of(environment, schema, field, value).await?
                    else {
                        Self::clear_resized(schema, field, values);
                        continue;
                    };
                    let store = Self::store(environment, schema, field)?;
                    Self::check_size(schema, field, content.len())?;
                    match field.kind {
                        FieldKind::Image { .. } => {
                            self.keep_image(environment, &store, schema, field, &content, values)
                                .await?
                        }
                        _ => self.keep(&store, &content, None).await?,
                    }
                }
                _ => continue,
            };
            values.insert(&field_name, normalized);
        }
        Ok(())
    }

    /// The image scaled to each bound; a refused image (not an image, too
    /// many pixels) is refused to the user in their language.
    async fn fit(
        environment: &Environment,
        content: &[u8],
        bounds: Vec<(u32, u32)>,
    ) -> Result<(&'static str, Vec<Vec<u8>>), OrmError> {
        ImageProcessor::fit_many(content.to_vec(), bounds)
            .await
            .map_err(|error| match error {
                TransportError::Refused(term) => environment.user_error(term),
                other => other.into(),
            })
    }

    /// What `ir.attachment` keeps about a content this normalizer stored.
    pub(crate) fn content(&self, reference: &str) -> Option<&StoredContent> {
        self.contents.get(reference)
    }

    /// The bytes to store for a written value: the bytes themselves, or the
    /// content of an existing reference; `None` for an empty value or a
    /// reference this normalizer already stored as it is.
    async fn content_of(
        &self,
        environment: &Environment,
        schema: &ModelSchema,
        field: &FieldDefinition,
        value: &Value,
    ) -> Result<Option<Vec<u8>>, OrmError> {
        match value {
            Value::Bytes(content) => Ok(Some(content.clone())),
            Value::Text(reference) if !ContentHash::is_valid(reference) => {
                Err(CrisolError::Validation(format!(
                    "`{}.{}` takes content bytes or a content reference",
                    schema.name, field.name
                ))
                .into())
            }
            Value::Text(reference)
                if self.contents.contains_key(reference)
                    && !matches!(field.kind, FieldKind::Image { .. }) =>
            {
                Ok(None)
            }
            Value::Text(reference) => {
                let store = Self::store(environment, schema, field)?;
                Ok(Some(store.load(reference).await?))
            }
            _ => Ok(None),
        }
    }

    /// Checks the image, keeps it scaled to the field's bounds and writes
    /// every image resized from it in `values`.
    async fn keep_image(
        &mut self,
        environment: &Environment,
        store: &Arc<dyn AttachmentStore>,
        schema: &ModelSchema,
        field: &FieldDefinition,
        content: &[u8],
        values: &mut FieldValues,
    ) -> Result<Value, OrmError> {
        let FieldKind::Image {
            max_width,
            max_height,
            ..
        } = field.kind
        else {
            Self::fit(environment, content, Vec::new()).await?;
            return Ok(Value::Null);
        };
        let mut targets = vec![(None, (max_width, max_height))];
        for resized in Self::resized_fields(schema, field) {
            if let FieldKind::Image {
                max_width,
                max_height,
                ..
            } = resized.kind
            {
                targets.push((Some(resized.name.clone()), (max_width, max_height)));
            }
        }
        let bounds = targets.iter().map(|(_, bounds)| *bounds).collect();
        let (mimetype, copies) = Self::fit(environment, content, bounds).await?;
        let mut reference = Value::Null;
        for ((resized, _), copy) in targets.into_iter().zip(copies) {
            let kept = self.keep(store, &copy, Some(mimetype)).await?;
            match resized {
                Some(resized) => values.insert(&resized, kept),
                None => reference = kept,
            }
        }
        Ok(reference)
    }

    /// Emptying an image empties its resized copies.
    fn clear_resized(schema: &ModelSchema, field: &FieldDefinition, values: &mut FieldValues) {
        if values.get(&field.name).is_some_and(Value::is_null) {
            for resized in Self::resized_fields(schema, field) {
                values.insert(&resized.name, Value::Null);
            }
        }
    }

    fn resized_fields<'a>(
        schema: &'a ModelSchema,
        field: &'a FieldDefinition,
    ) -> impl Iterator<Item = &'a FieldDefinition> {
        schema
            .fields()
            .iter()
            .filter(|candidate| candidate.resized_from.as_deref() == Some(field.name.as_str()))
    }

    /// Stores a content and remembers its size and type (detected unless known).
    async fn keep(
        &mut self,
        store: &Arc<dyn AttachmentStore>,
        content: &[u8],
        mimetype: Option<&str>,
    ) -> Result<Value, OrmError> {
        let checksum = store.store(content).await?;
        let stored = StoredContent {
            checksum: checksum.clone(),
            file_size: i64::try_from(content.len()).unwrap_or(i64::MAX),
            mimetype: mimetype
                .unwrap_or_else(|| MimeSniffer::detect(content, None))
                .to_owned(),
        };
        self.contents.insert(checksum.clone(), stored);
        Ok(Value::Text(checksum))
    }

    fn store(
        environment: &Environment,
        schema: &ModelSchema,
        field: &FieldDefinition,
    ) -> Result<Arc<dyn AttachmentStore>, OrmError> {
        environment
            .services()
            .attachment_store
            .clone()
            .ok_or_else(|| {
                OrmError::Attachment(format!(
                    "`{}.{}` needs an attachment store in the environment",
                    schema.name, field.name
                ))
            })
    }

    fn check_size(
        schema: &ModelSchema,
        field: &FieldDefinition,
        size: usize,
    ) -> Result<(), CrisolError> {
        match field.kind {
            FieldKind::Image { max_bytes, .. } if size as u64 > max_bytes => {
                Err(CrisolError::Validation(format!(
                    "`{}.{}` accepts images up to {max_bytes} bytes, got {size}",
                    schema.name, field.name
                )))
            }
            _ => Ok(()),
        }
    }
}

impl Default for ValuesNormalizer {
    fn default() -> Self {
        Self::new()
    }
}
