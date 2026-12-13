use std::sync::Arc;

use super::{
    AggregateDefinition, ComputeSource, DynamicDefault, FieldComputation, FieldComputer,
    FieldConfidentiality, FieldDefault, FieldDigits, FieldIndex, FieldInverse, FieldKind,
    FieldPath, FieldSearch, FieldTranslation, InverseSource, OnDelete, RelatedField,
    SelectionOption, SettingsParameters,
};
use crate::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct FieldDefinition {
    pub name: String,
    pub kind: FieldKind,
    pub string: String,
    pub help: String,
    pub required: bool,
    pub readonly: bool,
    pub index: FieldIndex,
    pub confidentiality: FieldConfidentiality,
    pub translation: FieldTranslation,
    pub default: Option<FieldDefault>,
    pub computation: Option<FieldComputation>,
    pub related: Option<RelatedField>,
    pub resized_from: Option<String>,
    pub settings: SettingsParameters,
    pub selection_method: Option<String>,
    pub tracking: Option<u32>,
    pub digits: Option<FieldDigits>,
    pub currency_field: Option<String>,
    pub model_field: Option<String>,
    pub copy: Option<bool>,
}

impl FieldDefinition {
    pub(crate) const DEFAULT_IMAGE_MAX_BYTES: u64 = 10 * 1024 * 1024;

    pub fn new(name: &str, kind: FieldKind) -> Self {
        let index = if matches!(kind, FieldKind::Many2one { .. }) {
            FieldIndex::Btree
        } else {
            FieldIndex::None
        };
        Self {
            name: name.to_owned(),
            kind,
            string: name.to_owned(),
            help: String::new(),
            required: false,
            readonly: false,
            index,
            confidentiality: FieldConfidentiality::Public,
            translation: FieldTranslation::Untranslated,
            default: None,
            computation: None,
            related: None,
            resized_from: None,
            settings: SettingsParameters::default(),
            selection_method: None,
            tracking: None,
            model_field: None,
            copy: None,
            digits: None,
            currency_field: None,
        }
    }

    pub fn char(name: &str) -> Self {
        Self::new(name, FieldKind::Char)
    }

    pub fn text(name: &str) -> Self {
        Self::new(name, FieldKind::Text)
    }

    pub fn html(name: &str) -> Self {
        Self::new(name, FieldKind::Html)
    }

    pub fn binary(name: &str) -> Self {
        Self::new(name, FieldKind::Binary)
    }

    pub fn image(name: &str) -> Self {
        Self::new(
            name,
            FieldKind::Image {
                max_bytes: Self::DEFAULT_IMAGE_MAX_BYTES,
                max_width: 0,
                max_height: 0,
            },
        )
    }

    pub fn properties(name: &str) -> Self {
        Self::new(name, FieldKind::Properties)
    }

    pub fn boolean(name: &str) -> Self {
        Self::new(name, FieldKind::Boolean)
    }

    pub fn integer(name: &str) -> Self {
        Self::new(name, FieldKind::Integer)
    }

    pub fn float(name: &str) -> Self {
        Self::new(name, FieldKind::Float)
    }

    pub fn monetary(name: &str) -> Self {
        Self::new(name, FieldKind::Monetary)
    }

    pub fn date(name: &str) -> Self {
        Self::new(name, FieldKind::Date)
    }

    pub fn datetime(name: &str) -> Self {
        Self::new(name, FieldKind::DateTime)
    }

    pub fn json(name: &str) -> Self {
        Self::new(name, FieldKind::Json)
    }

    pub fn selection(name: &str, options: &[(&str, &str)]) -> Self {
        let options = options
            .iter()
            .map(|(value, label)| SelectionOption::new(value, label))
            .collect();
        Self::new(name, FieldKind::Selection(options))
    }

    pub fn selection_from(name: &str, method: &str) -> Self {
        let mut definition = Self::new(name, FieldKind::Selection(Vec::new()));
        definition.selection_method = Some(method.to_owned());
        definition
    }

    pub fn many2one(name: &str, comodel: &str) -> Self {
        Self::new(
            name,
            FieldKind::Many2one {
                comodel: comodel.to_owned(),
                on_delete: OnDelete::SetNull,
            },
        )
    }

    pub fn one2many(name: &str, comodel: &str, inverse: &str) -> Self {
        Self::new(
            name,
            FieldKind::One2many {
                comodel: comodel.to_owned(),
                inverse: inverse.to_owned(),
            },
        )
    }

    pub fn many2many(
        name: &str,
        comodel: &str,
        relation: &str,
        column: &str,
        comodel_column: &str,
    ) -> Self {
        Self::new(
            name,
            FieldKind::Many2many {
                comodel: comodel.to_owned(),
                relation: relation.to_owned(),
                column: column.to_owned(),
                comodel_column: comodel_column.to_owned(),
            },
        )
    }

    pub fn string(mut self, label: &str) -> Self {
        self.string = label.to_owned();
        self
    }

    pub fn help(mut self, help: &str) -> Self {
        self.help = help.to_owned();
        self
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn readonly(mut self) -> Self {
        self.readonly = true;
        self
    }

    pub fn copy(mut self, copied: bool) -> Self {
        self.copy = Some(copied);
        self
    }

    pub fn is_copied(&self) -> bool {
        self.copy.unwrap_or_else(|| {
            !matches!(self.kind, FieldKind::One2many { .. })
                && self.computation.is_none()
                && self.related.is_none()
                && self.resized_from.is_none()
        })
    }

    pub fn index(mut self, index: bool) -> Self {
        self.index = if index {
            FieldIndex::Btree
        } else {
            FieldIndex::None
        };
        self
    }

    pub fn trigram_index(mut self) -> Self {
        self.index = FieldIndex::Trigram;
        self
    }

    pub fn btree_and_trigram_index(mut self) -> Self {
        self.index = FieldIndex::BtreeAndTrigram;
        self
    }

    pub fn tracking(mut self, sequence: u32) -> Self {
        self.tracking = Some(sequence);
        self
    }

    pub fn digits(mut self, precision: u32, scale: u32) -> Self {
        self.digits = Some(FieldDigits::Fixed { precision, scale });
        self
    }

    pub fn decimal_precision(mut self, name: &str) -> Self {
        self.digits = Some(FieldDigits::Named(name.to_owned()));
        self
    }

    pub fn currency_field(mut self, field_name: &str) -> Self {
        self.currency_field = Some(field_name.to_owned());
        self
    }

    pub fn model_field(mut self, model_field: &str) -> Self {
        self.model_field = Some(model_field.to_owned());
        self
    }

    pub fn sensitive(mut self) -> Self {
        self.confidentiality = FieldConfidentiality::Sensitive;
        self
    }

    pub fn secret(mut self) -> Self {
        self.confidentiality = FieldConfidentiality::Secret;
        self
    }

    pub fn is_confidential(&self) -> bool {
        self.confidentiality != FieldConfidentiality::Public
    }

    pub fn translate(mut self) -> Self {
        self.translation = FieldTranslation::Whole;
        self
    }

    pub fn translate_terms(mut self) -> Self {
        self.translation = FieldTranslation::ByTerms;
        self
    }

    pub fn default(mut self, value: impl Into<Value>) -> Self {
        self.default = Some(FieldDefault::Value(value.into()));
        self
    }

    pub fn default_value(&self) -> Option<&Value> {
        match &self.default {
            Some(FieldDefault::Value(value)) => Some(value),
            _ => None,
        }
    }

    pub fn default_user(self) -> Self {
        self.dynamic(DynamicDefault::CurrentUser)
    }

    pub fn default_company(self) -> Self {
        self.dynamic(DynamicDefault::CurrentCompany)
    }

    pub fn default_today(self) -> Self {
        self.dynamic(DynamicDefault::Today)
    }

    pub fn default_now(self) -> Self {
        self.dynamic(DynamicDefault::Now)
    }

    pub fn default_language(self) -> Self {
        self.dynamic(DynamicDefault::Language)
    }

    pub fn default_timezone(self) -> Self {
        self.dynamic(DynamicDefault::Timezone)
    }

    fn dynamic(mut self, default: DynamicDefault) -> Self {
        self.default = Some(FieldDefault::Dynamic(default));
        self
    }

    pub fn max_bytes(mut self, limit: u64) -> Self {
        if let FieldKind::Image { max_bytes, .. } = &mut self.kind {
            *max_bytes = limit;
        }
        self
    }

    pub fn max_size(mut self, width: u32, height: u32) -> Self {
        if let FieldKind::Image {
            max_width,
            max_height,
            ..
        } = &mut self.kind
        {
            *max_width = width;
            *max_height = height;
        }
        self
    }

    pub fn resized_from(mut self, source: &str) -> Self {
        self.resized_from = Some(source.to_owned());
        self.readonly = true;
        self
    }

    pub fn config_parameter(mut self, key: &str) -> Self {
        self.settings.config_parameter = Some(key.to_owned());
        self
    }

    pub fn implied_group(mut self, xml_id: &str) -> Self {
        self.settings.implied_group = Some(xml_id.to_owned());
        self
    }

    pub fn group(mut self, xml_ids: &str) -> Self {
        self.settings.group = Some(xml_ids.to_owned());
        self
    }

    pub fn default_model(mut self, model: &str) -> Self {
        self.settings.default_model = Some(model.to_owned());
        self
    }

    pub fn on_delete(mut self, policy: OnDelete) -> Self {
        if let FieldKind::Many2one { on_delete, .. } = &mut self.kind {
            *on_delete = policy;
        }
        self
    }

    pub fn computed(self, depends: &[&str], computer: Arc<dyn FieldComputer>) -> Self {
        self.computed_by(depends, ComputeSource::Function(computer))
    }

    pub fn computed_by_method(self, depends: &[&str], method: &str) -> Self {
        self.computed_by(depends, ComputeSource::Method(method.to_owned()))
    }

    fn computed_by(mut self, depends: &[&str], computer: ComputeSource) -> Self {
        self.computation = Some(FieldComputation::SameRecord {
            depends: depends.iter().copied().map(FieldPath::new).collect(),
            computer,
            stored: false,
            inverse: None,
            search: None,
        });
        self.readonly = true;
        self
    }

    pub fn inverse(self, inverter: Arc<dyn FieldInverse>) -> Self {
        self.inverse_by(InverseSource::Function(inverter))
    }

    pub fn inverse_method(self, method: &str) -> Self {
        self.inverse_by(InverseSource::Method(method.to_owned()))
    }

    fn inverse_by(mut self, inverter: InverseSource) -> Self {
        if let Some(FieldComputation::SameRecord { inverse, .. }) = &mut self.computation {
            *inverse = Some(inverter);
            self.readonly = false;
        }
        self
    }

    pub fn search(mut self, searcher: Arc<dyn FieldSearch>) -> Self {
        if let Some(FieldComputation::SameRecord { search, .. }) = &mut self.computation {
            *search = Some(searcher);
        }
        self
    }

    pub fn writable(mut self) -> Self {
        self.readonly = false;
        self
    }

    pub fn aggregate(mut self, aggregate: AggregateDefinition) -> Self {
        self.computation = Some(FieldComputation::Aggregate(aggregate));
        self.readonly = true;
        self
    }

    pub fn related(mut self, path: &str) -> Self {
        self.related = Some(RelatedField::new(path));
        self
    }

    pub fn store(mut self) -> Self {
        if let Some(related) = &mut self.related {
            related.stored = true;
        }
        if let Some(FieldComputation::SameRecord { stored, .. }) = &mut self.computation {
            *stored = true;
        }
        self
    }

    pub fn has_column(&self) -> bool {
        self.kind.has_column()
            && self.related.as_ref().is_none_or(|related| related.stored)
            && !self.is_computed_on_read()
    }

    pub fn is_computed_on_read(&self) -> bool {
        matches!(
            self.computation,
            Some(FieldComputation::SameRecord { stored: false, .. })
        )
    }

    pub fn is_related_through_path(&self) -> bool {
        self.related.as_ref().is_some_and(|related| !related.stored)
    }

    pub fn is_delegated(&self) -> bool {
        self.related
            .as_ref()
            .is_some_and(|related| related.delegated_through.is_some())
    }

    pub fn is_computed(&self) -> bool {
        self.computation.is_some()
    }

    pub fn accepts_writes(&self) -> bool {
        match &self.computation {
            None => true,
            Some(FieldComputation::Aggregate(_)) => false,
            Some(FieldComputation::SameRecord {
                stored: true,
                inverse,
                ..
            }) => inverse.is_some() || !self.readonly,
            Some(FieldComputation::SameRecord { inverse, .. }) => inverse.is_some(),
        }
    }
}
