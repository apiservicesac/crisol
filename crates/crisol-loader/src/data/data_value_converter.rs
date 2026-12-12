use crisol_core::{CrisolError, ExternalIdentifier, FieldDefinition, FieldKind, Value};
use crisol_orm::Environment;
use crisol_views::{DataValue, XmlDocumentWriter};

use crate::LoaderError;

pub(crate) struct DataValueConverter;

impl DataValueConverter {
    pub(crate) async fn convert(
        environment: &mut Environment,
        field: &FieldDefinition,
        value: &DataValue,
        current_module: &str,
    ) -> Result<Value, LoaderError> {
        let invalid =
            |reason: &str| CrisolError::Validation(format!("field `{}`: {reason}", field.name));
        Ok(match (value, &field.kind) {
            (DataValue::Reference(reference), FieldKind::Many2one { .. }) => {
                let identifier = ExternalIdentifier::parse_in(reference, current_module)?;
                Value::Integer(Self::record_id(environment, &identifier).await?)
            }
            (DataValue::Reference(_), _) => {
                return Err(invalid("`ref` is only valid on many2one fields").into());
            }
            (DataValue::References(references), FieldKind::Many2many { .. }) => {
                let mut ids = Vec::with_capacity(references.len());
                for reference in references {
                    let identifier = ExternalIdentifier::parse_in(reference, current_module)?;
                    ids.push(Self::record_id(environment, &identifier).await?);
                }
                Value::Ids(ids)
            }
            (DataValue::References(_), _) => {
                return Err(invalid("`refs` is only valid on many2many fields").into());
            }
            (DataValue::Xml(element), FieldKind::Text | FieldKind::Char | FieldKind::Html) => {
                Value::Text(XmlDocumentWriter::write(element))
            }
            (DataValue::Xml(_), _) => return Err(invalid("XML content needs a text field").into()),
            (DataValue::Integer(number), _) => Value::Integer(*number),
            (DataValue::Float(number), _) => Value::Float(*number),
            (DataValue::Boolean(flag), _) => Value::Boolean(*flag),
            (DataValue::Text(text), FieldKind::Many2one { .. }) if text.trim().is_empty() => {
                Value::Null
            }
            (DataValue::Text(text), kind) => Self::text(text, kind)
                .ok_or_else(|| invalid(&format!("`{text}` is not a valid {}", kind.type_name())))?,
        })
    }

    async fn record_id(
        environment: &mut Environment,
        identifier: &ExternalIdentifier,
    ) -> Result<i64, LoaderError> {
        environment
            .reference_optional(&identifier.to_string())
            .await?
            .ok_or_else(|| LoaderError::UnknownExternalIdentifier(identifier.to_string()))
    }

    fn text(text: &str, kind: &FieldKind) -> Option<Value> {
        Some(match kind {
            FieldKind::Char | FieldKind::Text | FieldKind::Html | FieldKind::Selection(_) => {
                Value::Text(text.to_owned())
            }
            FieldKind::Monetary | FieldKind::Date | FieldKind::DateTime => {
                Value::Text(text.trim().to_owned())
            }
            FieldKind::Integer => Value::Integer(text.trim().parse().ok()?),
            FieldKind::Float => Value::Float(text.trim().parse().ok()?),
            FieldKind::Boolean => Value::Boolean(DataValue::parse_boolean(text.trim())?),
            FieldKind::Json | FieldKind::Properties => {
                Value::Json(serde_json::from_str(text).ok()?)
            }
            FieldKind::Binary | FieldKind::Image { .. } => {
                Value::from_json(kind, &serde_json::Value::String(text.trim().to_owned())).ok()?
            }
            FieldKind::Many2one { .. }
            | FieldKind::One2many { .. }
            | FieldKind::Many2many { .. } => return None,
        })
    }
}
