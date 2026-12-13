use crisol_core::typed::{Many2one, TypedModel};
use crisol_core::{FieldDefinition, ModelExtension, OnDelete, Value};
use crisol_macros::{extend, model};
use rust_decimal::Decimal;

#[model(name = "res.currency", description = "Currency")]
pub struct Currency {
    #[field(required)]
    pub name: String,
}

#[extend(model = "test.partner")]
pub struct PartnerCredit {
    #[field(default = 0, help = "Maximum amount owed")]
    pub credit_limit: Decimal,
    #[field(string = "Tax ID", index = "trigram")]
    pub vat: Option<String>,
    #[field(on_delete = "restrict")]
    pub currency_id: Option<Many2one<Currency>>,
    #[field(selection = [("good", "Good"), ("blocked", "Blocked")], default = "good")]
    pub credit_state: String,
}

#[test]
fn extension_lists_its_fields_for_the_extended_model() {
    let expected = ModelExtension::new("test.partner")
        .field(
            FieldDefinition::monetary("credit_limit")
                .string("Credit Limit")
                .help("Maximum amount owed")
                .default(Value::Integer(0)),
        )
        .field(
            FieldDefinition::char("vat")
                .string("Tax ID")
                .trigram_index(),
        )
        .field(
            FieldDefinition::many2one("currency_id", "res.currency")
                .string("Currency")
                .on_delete(OnDelete::Restrict),
        )
        .field(
            FieldDefinition::selection("credit_state", &[("good", "Good"), ("blocked", "Blocked")])
                .string("Credit State")
                .default("good"),
        );
    assert_eq!(PartnerCredit::extension(), expected);
}

#[test]
fn extension_names_and_reads_the_extended_model() {
    assert_eq!(PartnerCredit::NAME, "test.partner");
    assert_eq!(<PartnerCredit as TypedModel>::MODEL, "test.partner");
    assert_eq!(
        PartnerCredit::FIELD_NAMES,
        ["credit_limit", "vat", "currency_id", "credit_state"]
    );
}

#[extend(
    model = "test.partner",
    owner = "salesperson_id",
    company = "branch_id"
)]
pub struct PartnerOwnership {
    pub salesperson_id: Option<i64>,
    pub branch_id: Option<i64>,
}

#[test]
fn extension_declares_the_owner_and_company_fields() {
    let extension = PartnerOwnership::extension();
    assert_eq!(extension.owner.as_deref(), Some("salesperson_id"));
    assert_eq!(extension.company.as_deref(), Some("branch_id"));
}

#[test]
fn models_and_extensions_name_their_fields_with_constants() {
    assert_eq!(Currency::FIELD_NAME, "name");
    assert_eq!(PartnerOwnership::FIELD_SALESPERSON_ID, "salesperson_id");
}

#[model(name = "res.copy.sample", description = "Copy sample")]
pub struct CopySample {
    pub name: String,
    #[field(copy = false)]
    pub reference: Option<String>,
}

#[test]
fn copy_option_marks_fields_a_copy_leaves_out() {
    let definition = CopySample::definition();
    let field = |name: &str| {
        definition
            .fields
            .iter()
            .find(|field| field.name == name)
            .unwrap()
    };
    assert!(field("name").is_copied());
    assert!(!field("reference").is_copied());
}
