use std::collections::HashMap;
use std::sync::Arc;

use crate::support::TestDatabase;
use crisol_core::{BoxFuture, CrisolError, FieldDefinition, ModelDefinition, ModuleManifest};
use crisol_orm::{Environment, Module, OrmError, PrecisionProvider, RegistryBuilder};

/// "Product Price" keeps 4 decimals; other names are unknown.
struct FixedPrecisions;

impl PrecisionProvider for FixedPrecisions {
    fn digits<'a>(
        &'a self,
        _environment: &'a mut Environment,
        names: &'a [String],
    ) -> BoxFuture<'a, Result<HashMap<String, u32>, OrmError>> {
        let known = names
            .iter()
            .filter(|name| *name == "Product Price")
            .map(|name| (name.clone(), 4))
            .collect();
        Box::pin(async move { Ok(known) })
    }
}

struct PricingModule {
    line: ModelDefinition,
}

impl Module for PricingModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("pricing", "1.0.0", "Prices")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("x.currency", "Currency").field(FieldDefinition::char("name")),
        );
        registry.model(self.line.clone());
        registry.precision_provider(Arc::new(FixedPrecisions));
    }
}

fn line() -> ModelDefinition {
    ModelDefinition::new("x.line", "Line")
        .field(FieldDefinition::many2one("currency_id", "x.currency"))
        .field(FieldDefinition::many2one(
            "company_currency_id",
            "x.currency",
        ))
        .field(FieldDefinition::monetary("amount"))
        .field(FieldDefinition::monetary("company_amount").currency_field("company_currency_id"))
        .field(FieldDefinition::monetary("rate").digits(16, 12))
        .field(FieldDefinition::float("price").decimal_precision("Product Price"))
        .field(FieldDefinition::float("weight").decimal_precision("Stock Weight"))
        .field(FieldDefinition::float("ratio"))
}

fn build(line: ModelDefinition) -> Result<crisol_orm::Registry, CrisolError> {
    RegistryBuilder::build(&[&PricingModule { line }], &["pricing".to_owned()])
}

#[test]
fn amounts_take_the_currency_id_of_their_model_unless_they_name_another() {
    let registry = build(line()).unwrap();
    let schema = registry.model("x.line").unwrap();
    let currency_field = |name: &str| schema.field(name).unwrap().currency_field.clone();
    assert_eq!(currency_field("amount").as_deref(), Some("currency_id"));
    assert_eq!(
        currency_field("company_amount").as_deref(),
        Some("company_currency_id")
    );
    assert_eq!(
        currency_field("rate"),
        None,
        "a decimal with digits is no amount"
    );
}

#[test]
fn digits_and_currency_fields_must_fit_their_field() {
    for wrong in [
        line().field(FieldDefinition::char("code").digits(16, 2)),
        line().field(FieldDefinition::monetary("total").currency_field("name_of_nothing")),
        line().field(
            FieldDefinition::monetary("fee")
                .currency_field("currency_id")
                .digits(16, 2),
        ),
    ] {
        assert!(
            matches!(build(wrong), Err(CrisolError::InvalidDefinition(_))),
            "a misplaced digits or currency_field is refused"
        );
    }
}

#[tokio::test]
async fn named_precisions_resolve_through_the_provider() {
    let module = PricingModule { line: line() };
    let database =
        TestDatabase::synchronized("orm2_numeric_attributes", &[&module], &["pricing"]).await;
    let mut environment = database.environment().await;
    let digits = environment.field_digits("x.line").await.unwrap();
    assert_eq!(digits.get("price"), Some(&(16, 4)));
    assert_eq!(
        digits.get("weight"),
        Some(&(16, 2)),
        "an unknown name keeps 2 decimals"
    );
    assert_eq!(digits.get("rate"), Some(&(16, 12)));
    assert_eq!(digits.get("ratio"), None);
    assert_eq!(digits.get("amount"), None);
}
