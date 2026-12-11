use std::fmt;

/// Where a `.po` entry comes from, as written after `#:` (Odoo format):
///
/// - `model:res.country,name:base.pe`: the whole value of a translatable field of a data record;
/// - `model_terms:ir.ui.view,arch_db:base.view_partner_form`: one term inside a field translated
///   term by term (view architectures);
/// - `code:crates/crisol-server/src/serialization/value_labeler.rs:0`: a message of the source code.
///
/// Sorted like Odoo's export: code, then model, then model terms.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PoReference {
    Code {
        path: String,
    },
    Model {
        model: String,
        field: String,
        xml_id: String,
    },
    ModelTerms {
        model: String,
        field: String,
        xml_id: String,
    },
}

impl PoReference {
    pub(crate) const MODEL_PREFIX: &'static str = "model:";
    pub(crate) const MODEL_TERMS_PREFIX: &'static str = "model_terms:";
    pub(crate) const CODE_PREFIX: &'static str = "code:";
    /// Odoo writes every code reference at line 0 so moving code leaves `.po` files unchanged.
    pub(crate) const CODE_LINE: &'static str = "0";

    /// Reads one occurrence; deprecated or unknown kinds (`selection:`,
    /// `sql_constraint:`) give `None`.
    pub fn parse(occurrence: &str) -> Option<Self> {
        if let Some(rest) = occurrence.strip_prefix(Self::MODEL_TERMS_PREFIX) {
            let (model, field, xml_id) = Self::record_parts(rest)?;
            return Some(Self::ModelTerms {
                model,
                field,
                xml_id,
            });
        }
        if let Some(rest) = occurrence.strip_prefix(Self::MODEL_PREFIX) {
            let (model, field, xml_id) = Self::record_parts(rest)?;
            return Some(Self::Model {
                model,
                field,
                xml_id,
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

    pub fn model(model: &str, field: &str, xml_id: &str) -> Self {
        Self::Model {
            model: model.to_owned(),
            field: field.to_owned(),
            xml_id: xml_id.to_owned(),
        }
    }

    pub fn model_terms(model: &str, field: &str, xml_id: &str) -> Self {
        Self::ModelTerms {
            model: model.to_owned(),
            field: field.to_owned(),
            xml_id: xml_id.to_owned(),
        }
    }

    pub fn code(path: &str) -> Self {
        Self::Code {
            path: path.to_owned(),
        }
    }

    /// `res.country,name:base.pe` → (`res.country`, `name`, `base.pe`).
    fn record_parts(text: &str) -> Option<(String, String, String)> {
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
        (valid_model && valid(field) && valid(module) && !name.is_empty())
            .then(|| (model.to_owned(), field.to_owned(), xml_id.to_owned()))
    }
}

impl fmt::Display for PoReference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Model {
                model,
                field,
                xml_id,
            } => write!(formatter, "{}{model},{field}:{xml_id}", Self::MODEL_PREFIX),
            Self::ModelTerms {
                model,
                field,
                xml_id,
            } => write!(
                formatter,
                "{}{model},{field}:{xml_id}",
                Self::MODEL_TERMS_PREFIX
            ),
            Self::Code { path } => {
                write!(formatter, "{}{path}:{}", Self::CODE_PREFIX, Self::CODE_LINE)
            }
        }
    }
}
