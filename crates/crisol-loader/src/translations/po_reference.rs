use std::fmt;

use crisol_core::ExternalIdentifier;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PoReference {
    Code {
        path: String,
    },
    Model {
        model: String,
        field: String,
        identifier: ExternalIdentifier,
    },
    ModelTerms {
        model: String,
        field: String,
        identifier: ExternalIdentifier,
    },
}

impl PoReference {
    pub(crate) const MODEL_PREFIX: &'static str = "model:";
    pub(crate) const MODEL_TERMS_PREFIX: &'static str = "model_terms:";
    pub(crate) const CODE_PREFIX: &'static str = "code:";
    pub(crate) const CODE_LINE: &'static str = "0";

    pub fn parse(occurrence: &str) -> Option<Self> {
        if let Some(rest) = occurrence.strip_prefix(Self::MODEL_TERMS_PREFIX) {
            let (model, field, identifier) = Self::record_parts(rest)?;
            return Some(Self::ModelTerms {
                model,
                field,
                identifier,
            });
        }
        if let Some(rest) = occurrence.strip_prefix(Self::MODEL_PREFIX) {
            let (model, field, identifier) = Self::record_parts(rest)?;
            return Some(Self::Model {
                model,
                field,
                identifier,
            });
        }
        let rest = occurrence.strip_prefix(Self::CODE_PREFIX)?;
        let path = match rest.rsplit_once(':') {
            Some((path, line)) if line.chars().all(|character| character.is_ascii_digit()) => path,
            _ => rest,
        };
        (!path.is_empty()).then(|| Self::Code {
            path: path.to_owned(),
        })
    }

    pub fn model(model: &str, field: &str, identifier: ExternalIdentifier) -> Self {
        Self::Model {
            model: model.to_owned(),
            field: field.to_owned(),
            identifier,
        }
    }

    pub fn model_terms(model: &str, field: &str, identifier: ExternalIdentifier) -> Self {
        Self::ModelTerms {
            model: model.to_owned(),
            field: field.to_owned(),
            identifier,
        }
    }

    pub fn code(path: &str) -> Self {
        Self::Code {
            path: path.to_owned(),
        }
    }

    fn record_parts(text: &str) -> Option<(String, String, ExternalIdentifier)> {
        let (model, rest) = text.split_once(',')?;
        let (field, xml_id) = rest.split_once(':')?;
        let (module, name) = xml_id.split_once('.')?;
        let valid = |part: &str| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|character| character.is_alphanumeric() || character == '_')
        };
        let valid_model = !model.is_empty()
            && model
                .chars()
                .all(|character| character.is_alphanumeric() || matches!(character, '_' | '.'));
        (valid_model && valid(field) && valid(module) && !name.is_empty()).then(|| {
            (
                model.to_owned(),
                field.to_owned(),
                ExternalIdentifier::new(module.to_owned(), name.to_owned()),
            )
        })
    }
}

impl fmt::Display for PoReference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Model {
                model,
                field,
                identifier,
            } => write!(
                formatter,
                "{}{model},{field}:{identifier}",
                Self::MODEL_PREFIX
            ),
            Self::ModelTerms {
                model,
                field,
                identifier,
            } => write!(
                formatter,
                "{}{model},{field}:{identifier}",
                Self::MODEL_TERMS_PREFIX
            ),
            Self::Code { path } => {
                write!(formatter, "{}{path}:{}", Self::CODE_PREFIX, Self::CODE_LINE)
            }
        }
    }
}
