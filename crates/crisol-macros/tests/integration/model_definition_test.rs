use chrono::{DateTime, NaiveDate, Utc};
use crisol_core::typed::{Many2many, Many2one, ModelName, One2many, TypedModel};
use crisol_core::{
    AggregateDefinition, AggregateFunction, ComputeSource, CrisolError, FieldComputation,
    FieldComputer, FieldDefault, FieldDefinition, FieldIndex, FieldInverse, FieldKind, FieldPath,
    FieldValues, InverseSource, ModelDefinition, OnDelete, Order, SelectionOption, Value,
};
use crisol_macros::model;
use rust_decimal::Decimal;

pub struct ItemTotal;

impl FieldComputer for ItemTotal {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let quantity = record.get("quantity").and_then(Value::as_decimal);
        let price = record.get("price_unit").and_then(Value::as_decimal);
        Ok(Value::Decimal(
            quantity.unwrap_or_default() * price.unwrap_or_default(),
        ))
    }
}

pub struct Doubled;

impl FieldComputer for Doubled {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let quantity = record.get("quantity").and_then(Value::as_decimal);
        Ok(Value::Decimal(quantity.unwrap_or_default() * Decimal::TWO))
    }
}

impl FieldInverse for Doubled {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError> {
        let doubled = values.get("doubled").and_then(Value::as_decimal);
        Ok(FieldValues::new().with("quantity", doubled.unwrap_or_default() / Decimal::TWO))
    }
}

#[model(name = "test.partner", description = "Contact", order = "name")]
pub struct Partner {
    #[field(required, index = "trigram")]
    pub name: String,
}

#[model(name = "product.tag")]
pub struct ProductTag {
    pub name: String,
}

#[model(
    name = "catalog.item",
    description = "Catalog item",
    order = "sequence, id desc"
)]
pub struct CatalogItem {
    pub id: i64,
    #[field(string = "Reference", required, index, help = "Internal reference")]
    pub name: String,
    #[field(text, sensitive)]
    pub notes: Option<String>,
    #[field(selection = [("draft", "Draft"), ("done", "Done")], default = "draft")]
    pub state: String,
    #[field(selection = "lang_get")]
    pub lang: Option<String>,
    #[field(default = true)]
    pub active: bool,
    #[field(default = 10)]
    pub sequence: i64,
    #[field(default = -1.5)]
    pub weight: f64,
    #[field(default = 1)]
    pub quantity: Decimal,
    pub price_unit: Decimal,
    #[field(compute = ItemTotal, store, depends = ["quantity", "price_unit"])]
    pub price_total: Decimal,
    #[field(compute = Doubled, inverse = Doubled, depends = ["quantity"])]
    pub doubled: Decimal,
    #[field(compute = ItemTotal, store, readonly = false, depends = ["quantity", "price_unit"])]
    pub suggested_total: Decimal,
    #[field(compute = "compute_list_price", inverse = "inverse_list_price", depends = ["price_unit"])]
    pub list_price: Decimal,
    pub available_on: Option<NaiveDate>,
    pub checked_at: Option<DateTime<Utc>>,
    pub metadata: serde_json::Value,
    #[field(on_delete = "restrict", index = "none")]
    pub partner_id: Many2one<Partner>,
    #[field(on_delete = "cascade")]
    pub parent_id: Option<Many2one<Self>>,
    #[field(inverse = "parent_id")]
    pub child_ids: One2many<Self>,
    #[field(
        relation = "catalog_item_tag_rel",
        column = "item_id",
        comodel_column = "tag_id"
    )]
    pub tag_ids: Many2many<ProductTag>,
    #[field(aggregate = "sum(child_ids.price_total)")]
    pub children_total: Decimal,
    #[field(aggregate = "count(child_ids)")]
    pub child_count: i64,
    #[field(aggregate = "max( child_ids.sequence )")]
    pub max_child_sequence: Option<i64>,
}

fn field<'a>(definition: &'a ModelDefinition, name: &str) -> &'a FieldDefinition {
    definition
        .fields
        .iter()
        .find(|field| field.name == name)
        .unwrap_or_else(|| panic!("field `{name}` is declared"))
}

#[test]
fn model_names_and_header_come_from_the_attribute() {
    let definition = CatalogItem::definition();
    assert_eq!(CatalogItem::NAME, "catalog.item");
    assert_eq!(<CatalogItem as ModelName>::NAME, "catalog.item");
    assert_eq!(definition.name, "catalog.item");
    assert_eq!(definition.description, "Catalog item");
    assert_eq!(
        definition.order,
        Order::by("sequence").then_by_descending("id")
    );
    let tag = ProductTag::definition();
    assert_eq!(tag.description, "product.tag");
    assert_eq!(tag.order, Order::by(ModelDefinition::DEFAULT_ORDER));
}

#[test]
fn id_is_read_but_not_declared() {
    let definition = CatalogItem::definition();
    assert!(definition.fields.iter().all(|field| field.name != "id"));
    assert_eq!(definition.fields.len(), 23);
    assert_eq!(CatalogItem::FIELD_NAMES.len(), 24);
    assert_eq!(CatalogItem::FIELD_NAMES[0], "id");
    assert_eq!(<CatalogItem as TypedModel>::MODEL, "catalog.item");
}

#[test]
fn simple_kinds_follow_the_rust_types() {
    let definition = CatalogItem::definition();
    let kinds = [
        ("name", FieldKind::Char),
        ("notes", FieldKind::Text),
        ("active", FieldKind::Boolean),
        ("sequence", FieldKind::Integer),
        ("weight", FieldKind::Float),
        ("quantity", FieldKind::Monetary),
        ("available_on", FieldKind::Date),
        ("checked_at", FieldKind::DateTime),
        ("metadata", FieldKind::Json),
        ("max_child_sequence", FieldKind::Integer),
    ];
    for (name, kind) in kinds {
        assert_eq!(field(&definition, name).kind, kind, "kind of `{name}`");
    }
    assert_eq!(
        field(&definition, "state").kind,
        FieldKind::Selection(vec![
            SelectionOption::new("draft", "Draft"),
            SelectionOption::new("done", "Done"),
        ])
    );
}

#[test]
fn relations_point_to_the_comodel_name() {
    let definition = CatalogItem::definition();
    assert_eq!(
        field(&definition, "partner_id").kind,
        FieldKind::Many2one {
            comodel: "test.partner".to_owned(),
            on_delete: OnDelete::Restrict,
        }
    );
    assert_eq!(
        field(&definition, "parent_id").kind,
        FieldKind::Many2one {
            comodel: "catalog.item".to_owned(),
            on_delete: OnDelete::Cascade,
        }
    );
    assert_eq!(
        field(&definition, "child_ids").kind,
        FieldKind::One2many {
            comodel: "catalog.item".to_owned(),
            inverse: "parent_id".to_owned(),
        }
    );
    assert_eq!(
        field(&definition, "tag_ids").kind,
        FieldKind::Many2many {
            comodel: "product.tag".to_owned(),
            relation: "catalog_item_tag_rel".to_owned(),
            column: "item_id".to_owned(),
            comodel_column: "tag_id".to_owned(),
        }
    );
}

#[test]
fn options_set_flags_indexes_and_defaults() {
    let definition = CatalogItem::definition();
    let name = field(&definition, "name");
    assert!(name.required);
    assert_eq!(name.index, FieldIndex::Btree);
    assert_eq!(name.help, "Internal reference");
    let notes = field(&definition, "notes");
    assert!(notes.confidentiality.is_sensitive());
    assert!(!notes.required);
    assert_eq!(notes.index, FieldIndex::None);
    assert_eq!(field(&definition, "partner_id").index, FieldIndex::None);
    assert_eq!(field(&definition, "parent_id").index, FieldIndex::Btree);
    assert_eq!(Partner::definition().fields[0].index, FieldIndex::Trigram);
    assert_eq!(
        field(&definition, "state").default,
        Some(FieldDefault::Value(Value::from("draft")))
    );
    assert_eq!(
        field(&definition, "active").default,
        Some(FieldDefault::Value(Value::Boolean(true)))
    );
    assert_eq!(
        field(&definition, "sequence").default,
        Some(FieldDefault::Value(Value::Integer(10)))
    );
    assert_eq!(
        field(&definition, "weight").default,
        Some(FieldDefault::Value(Value::Float(-1.5)))
    );
    assert_eq!(
        field(&definition, "quantity").default,
        Some(FieldDefault::Value(Value::Integer(1)))
    );
    assert_eq!(field(&definition, "price_unit").default, None);
}

#[test]
fn computed_and_aggregate_fields_are_readonly() {
    let definition = CatalogItem::definition();
    let total = field(&definition, "price_total");
    assert!(total.readonly);
    match &total.computation {
        Some(FieldComputation::SameRecord { depends, .. }) => {
            assert_eq!(depends, &["quantity", "price_unit"].map(FieldPath::new));
        }
        other => panic!("price_total should be computed, got {other:?}"),
    }
    let lang = field(&definition, "lang");
    assert_eq!(lang.selection_method.as_deref(), Some("lang_get"));
    assert_eq!(lang.kind, FieldKind::Selection(Vec::new()));
    let doubled = field(&definition, "doubled");
    assert!(!doubled.readonly && !doubled.has_column() && doubled.accepts_writes());
    let suggested = field(&definition, "suggested_total");
    assert!(!suggested.readonly && suggested.has_column() && suggested.accepts_writes());
    assert!(!total.accepts_writes());
    match &field(&definition, "list_price").computation {
        Some(FieldComputation::SameRecord {
            computer: ComputeSource::Method(compute),
            inverse: Some(InverseSource::Method(inverse)),
            stored: false,
            ..
        }) => {
            assert_eq!(
                (compute.as_str(), inverse.as_str()),
                ("compute_list_price", "inverse_list_price")
            );
        }
        other => panic!("list_price should be computed by methods, got {other:?}"),
    }
    let aggregates = [
        (
            "children_total",
            AggregateDefinition::sum("child_ids", "price_total"),
        ),
        ("child_count", AggregateDefinition::count("child_ids")),
        (
            "max_child_sequence",
            AggregateDefinition::of(AggregateFunction::Max, "child_ids", Some("sequence")),
        ),
    ];
    for (name, aggregate) in aggregates {
        let aggregate_field = field(&definition, name);
        assert!(aggregate_field.readonly, "`{name}` is readonly");
        assert_eq!(
            aggregate_field.computation,
            Some(FieldComputation::Aggregate(aggregate)),
            "aggregate of `{name}`"
        );
    }
}

#[test]
fn labels_are_derived_from_field_names_like_odoo() {
    let definition = CatalogItem::definition();
    let labels = [
        ("name", "Reference"),
        ("partner_id", "Partner"),
        ("tag_ids", "Tag"),
        ("child_ids", "Child"),
        ("children_total", "Children Total"),
        ("max_child_sequence", "Max Child Sequence"),
        ("available_on", "Available On"),
        ("state", "State"),
    ];
    for (name, label) in labels {
        assert_eq!(field(&definition, name).string, label, "label of `{name}`");
    }
}
