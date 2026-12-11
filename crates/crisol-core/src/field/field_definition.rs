use std::sync::Arc;

use super::{
    AggregateDefinition, ComputeSource, DynamicDefault, FieldComputation, FieldComputer,
    FieldConfidentiality, FieldDefault, FieldDigits, FieldIndex, FieldInverse, FieldKind,
    FieldSearch, FieldTranslation, InverseSource, OnDelete, RelatedField, SelectionOption,
    SettingsParameters,
};
use crate::Value;

/// A field as declared by a module. Built fluently:
/// `FieldDefinition::many2one("partner_id", "res.partner").string("Customer").required()`.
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
    /// Value taken through a path of many2one fields, see `RelatedField`.
    pub related: Option<RelatedField>,
    /// An image kept as a smaller copy of another image field of the same
    /// record, regenerated whenever that field is written (Odoo's
    /// `image_128 = fields.Image(related="image_1920", max_width=128, ...)`).
    pub resized_from: Option<String>,
    /// Where `res.config.settings` saves the field, see `SettingsParameters`.
    pub settings: SettingsParameters,
    /// A selection whose options a model method gives (Odoo's
    /// `selection='_lang_get'`): the method of the model declaring the
    /// field answers `[[value, label], ...]`.
    pub selection_method: Option<String>,
    /// Changes are logged in the record's chatter by `mail.thread`, in
    /// this order (Odoo's `tracking=True` / `tracking=2`).
    pub tracking: Option<u32>,
    /// The decimals of a float or monetary field (Odoo's `digits=`).
    pub digits: Option<FieldDigits>,
    /// On a monetary field, the many2one of the record holding its currency
    /// (Odoo's `currency_field=`); `currency_id` by default when the model
    /// has one.
    pub currency_field: Option<String>,
    /// On an integer field holding a record id, the char field naming its
    /// model (Odoo's `Many2oneReference(model_field='res_model')`): the
    /// permission engine's `related` scope follows it to the record.
    pub model_field: Option<String>,
}

impl FieldDefinition {
    /// Largest image accepted by `image` fields unless `max_bytes` says otherwise.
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

    /// Rich text; written values are sanitized (see the ORM's `HtmlSanitizer`).
    pub fn html(name: &str) -> Self {
        Self::new(name, FieldKind::Html)
    }

    /// File content stored outside the database (see the ORM's `AttachmentStore`).
    pub fn binary(name: &str) -> Self {
        Self::new(name, FieldKind::Binary)
    }

    /// An image, at most `DEFAULT_IMAGE_MAX_BYTES` unless `max_bytes` changes
    /// it, kept at its size unless `max_size` sets a bound.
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

    /// A JSON object of free-form properties, stored as `jsonb`.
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

    /// A selection whose options `method`, a method of the model, answers
    /// when they are needed (installed languages, timezones).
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

    /// Many2many with explicit relation table and columns, as in Odoo.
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

    pub fn index(mut self, index: bool) -> Self {
        self.index = if index {
            FieldIndex::Btree
        } else {
            FieldIndex::None
        };
        self
    }

    /// GIN trigram index for fast `ilike` searches on text columns.
    pub fn trigram_index(mut self) -> Self {
        self.index = FieldIndex::Trigram;
        self
    }

    /// Btree and trigram indexes: for a column ordered by and searched
    /// with `ilike`.
    pub fn btree_and_trigram_index(mut self) -> Self {
        self.index = FieldIndex::BtreeAndTrigram;
        self
    }

    /// Logs the field's changes in the chatter of models inheriting
    /// `mail.thread`, ordered by `sequence` (Odoo's `tracking=sequence`).
    pub fn tracking(mut self, sequence: u32) -> Self {
        self.tracking = Some(sequence);
        self
    }

    /// Keeps `scale` decimals of `precision` digits (Odoo's `digits=(16, 4)`).
    pub fn digits(mut self, precision: u32, scale: u32) -> Self {
        self.digits = Some(FieldDigits::Fixed { precision, scale });
        self
    }

    /// Keeps the decimals of a named `decimal.precision` (Odoo's
    /// `digits='Product Price'`).
    pub fn decimal_precision(mut self, name: &str) -> Self {
        self.digits = Some(FieldDigits::Named(name.to_owned()));
        self
    }

    /// The many2one of the record holding the currency of a monetary field.
    pub fn currency_field(mut self, field_name: &str) -> Self {
        self.currency_field = Some(field_name.to_owned());
        self
    }

    /// Makes an integer field a reference to a record of the model named by
    /// `model_field` (Odoo's `Many2oneReference`).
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

    /// Sensitive or secret: its values never reach logs.
    pub fn is_confidential(&self) -> bool {
        self.confidentiality != FieldConfidentiality::Public
    }

    /// Keeps one value per language (char, text and html fields): reads and
    /// searches use the environment's language, writes set that language.
    pub fn translate(mut self) -> Self {
        self.translation = FieldTranslation::Whole;
        self
    }

    /// Translated by terms: each text and label of the XML value has its own
    /// translation, so every language keeps the same structure.
    pub fn translate_terms(mut self) -> Self {
        self.translation = FieldTranslation::ByTerms;
        self
    }

    pub fn default(mut self, value: impl Into<Value>) -> Self {
        self.default = Some(FieldDefault::Value(value.into()));
        self
    }

    /// The constant default (`default=`); none for a dynamic one.
    pub fn default_value(&self) -> Option<&Value> {
        match &self.default {
            Some(FieldDefault::Value(value)) => Some(value),
            _ => None,
        }
    }

    /// Defaults to the user who creates the record (a many2one to `res.users`).
    pub fn default_user(self) -> Self {
        self.dynamic(DynamicDefault::CurrentUser)
    }

    /// Defaults to the current company of the user who creates the record.
    pub fn default_company(self) -> Self {
        self.dynamic(DynamicDefault::CurrentCompany)
    }

    /// Defaults to today's date when the record is created.
    pub fn default_today(self) -> Self {
        self.dynamic(DynamicDefault::Today)
    }

    /// Defaults to the moment the record is created.
    pub fn default_now(self) -> Self {
        self.dynamic(DynamicDefault::Now)
    }

    /// Defaults to the language of the user who creates the record.
    pub fn default_language(self) -> Self {
        self.dynamic(DynamicDefault::Language)
    }

    /// Defaults to the timezone of the user who creates the record.
    pub fn default_timezone(self) -> Self {
        self.dynamic(DynamicDefault::Timezone)
    }

    fn dynamic(mut self, default: DynamicDefault) -> Self {
        self.default = Some(FieldDefault::Dynamic(default));
        self
    }

    /// Largest accepted size of an `image` field, in bytes.
    pub fn max_bytes(mut self, limit: u64) -> Self {
        if let FieldKind::Image { max_bytes, .. } = &mut self.kind {
            *max_bytes = limit;
        }
        self
    }

    /// Scales written images down (keeping their aspect ratio, never up) to
    /// fit `width` × `height` pixels; 0 leaves that side unbounded.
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

    /// Keeps this image as a copy of the image field `source` of the same
    /// record scaled down to `max_size`; it cannot be written directly.
    pub fn resized_from(mut self, source: &str) -> Self {
        self.resized_from = Some(source.to_owned());
        self.readonly = true;
        self
    }

    /// A setting saved as the system parameter `key` (Odoo `config_parameter=`).
    pub fn config_parameter(mut self, key: &str) -> Self {
        self.settings.config_parameter = Some(key.to_owned());
        self
    }

    /// A `group_*` setting: the group (external identifier) that `group`
    /// implies while it is on (Odoo `implied_group=`).
    pub fn implied_group(mut self, xml_id: &str) -> Self {
        self.settings.implied_group = Some(xml_id.to_owned());
        self
    }

    /// The groups (comma separated external identifiers) that imply the
    /// `implied_group` of a `group_*` setting; `base.group_user` by default.
    pub fn group(mut self, xml_ids: &str) -> Self {
        self.settings.group = Some(xml_ids.to_owned());
        self
    }

    /// A `default_*` setting: the model whose field gets the value as a
    /// stored default (Odoo `default_model=`).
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

    /// Computed from fields of the same record each time it is read, without
    /// a column (Odoo's `compute=` with the default `store=False`); `store()`
    /// keeps it in a column recomputed when a dependency changes.
    pub fn computed(self, depends: &[&str], computer: Arc<dyn FieldComputer>) -> Self {
        self.computed_by(depends, ComputeSource::Function(computer))
    }

    /// Computed by a method of the model (Odoo's `compute='_compute_x'`),
    /// which may read other records through the environment; see
    /// `docs/06-orm-reference.md` for what it receives and answers.
    pub fn computed_by_method(self, depends: &[&str], method: &str) -> Self {
        self.computed_by(depends, ComputeSource::Method(method.to_owned()))
    }

    fn computed_by(mut self, depends: &[&str], computer: ComputeSource) -> Self {
        self.computation = Some(FieldComputation::SameRecord {
            depends: depends.iter().map(|name| (*name).to_owned()).collect(),
            computer,
            stored: false,
            inverse: None,
            search: None,
        });
        self.readonly = true;
        self
    }

    /// Lets a computed field be written: written values go through `inverse`,
    /// which gives the values of the fields it is computed from (Odoo's
    /// `inverse=`). A stored one keeps the written value too.
    pub fn inverse(self, inverter: Arc<dyn FieldInverse>) -> Self {
        self.inverse_by(InverseSource::Function(inverter))
    }

    /// Lets a computed field be written through a method of the model
    /// (Odoo's `inverse='_inverse_x'`), which may read other records.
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

    /// Lets a computed field without a column be searched: conditions on it
    /// become the domain `searcher` gives (Odoo's `search=`).
    pub fn search(mut self, searcher: Arc<dyn FieldSearch>) -> Self {
        if let Some(FieldComputation::SameRecord { search, .. }) = &mut self.computation {
            *search = Some(searcher);
        }
        self
    }

    /// Lets a stored computed field be written as is (Odoo's `readonly=False`
    /// on a computed field): a written value is kept until a dependency
    /// changes, and a value given at create replaces the computed one.
    pub fn writable(mut self) -> Self {
        self.readonly = false;
        self
    }

    pub fn aggregate(mut self, aggregate: AggregateDefinition) -> Self {
        self.computation = Some(FieldComputation::Aggregate(aggregate));
        self.readonly = true;
        self
    }

    /// Takes its value through `path` (`"partner_id.lang"`). Not stored unless
    /// `store()` is called; writable when the path is a single many2one hop.
    pub fn related(mut self, path: &str) -> Self {
        self.related = Some(RelatedField::new(path));
        self
    }

    /// Keeps a related or computed field in its own column, refreshed when
    /// the source or a dependency changes.
    pub fn store(mut self) -> Self {
        if let Some(related) = &mut self.related {
            related.stored = true;
        }
        if let Some(FieldComputation::SameRecord { stored, .. }) = &mut self.computation {
            *stored = true;
        }
        self
    }

    /// Whether the field owns a column in the model's table.
    pub fn has_column(&self) -> bool {
        self.kind.has_column()
            && self.related.as_ref().is_none_or(|related| related.stored)
            && !self.is_computed_on_read()
    }

    /// A computed field without a column, computed each time it is read.
    pub fn is_computed_on_read(&self) -> bool {
        matches!(
            self.computation,
            Some(FieldComputation::SameRecord { stored: false, .. })
        )
    }

    /// A related field read through its path instead of a column of its own.
    pub fn is_related_through_path(&self) -> bool {
        self.related.as_ref().is_some_and(|related| !related.stored)
    }

    /// A parent field seen on a child model through delegation inheritance.
    pub fn is_delegated(&self) -> bool {
        self.related
            .as_ref()
            .is_some_and(|related| related.delegated_through.is_some())
    }

    pub fn is_computed(&self) -> bool {
        self.computation.is_some()
    }

    /// Whether a computed field may be written: through its inverse, or as is
    /// when it is stored and declared writable. Other fields always may.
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
