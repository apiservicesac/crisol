use std::sync::Arc;

use crate::support::TestDatabase;
use crisol_core::{
    CodeTerm, CrisolError, FieldDefinition, FieldValues, ModelConstraint, ModelDefinition,
    ModelExtension, ModuleManifest, UserMessage, Value,
};
use crisol_orm::{Module, OrmError, RegistryBuilder};

struct DiscountBelowPrice;

impl DiscountBelowPrice {
    const ABOVE_PRICE: CodeTerm =
        CodeTerm::new("test", "discount above price on record %s", file!());
}

impl ModelConstraint for DiscountBelowPrice {
    fn check(&self, records: &[FieldValues]) -> Result<(), UserMessage> {
        for record in records {
            let price = record.get("price").and_then(Value::as_integer);
            let discount = record.get("discount").and_then(Value::as_integer);
            if discount > price {
                return Err(
                    UserMessage::new(Self::ABOVE_PRICE).argument(format!("{:?}", record.get("id")))
                );
            }
        }
        Ok(())
    }
}

struct CodeWithoutSpaces;

impl CodeWithoutSpaces {
    const SPACES: CodeTerm = CodeTerm::new("test", "`%s` has spaces", file!());
}

impl ModelConstraint for CodeWithoutSpaces {
    fn check(&self, records: &[FieldValues]) -> Result<(), UserMessage> {
        match records
            .iter()
            .filter_map(|record| record.get("code").and_then(Value::as_text))
            .find(|code| code.contains(' '))
        {
            Some(code) => Err(UserMessage::new(Self::SPACES).argument(code)),
            None => Ok(()),
        }
    }
}

struct ProductModule;

impl Module for ProductModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("product", "1.0.0", "Products")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("product.item", "Product")
                .field(FieldDefinition::char("name").required())
                .field(FieldDefinition::integer("price"))
                .field(FieldDefinition::integer("discount"))
                .field(FieldDefinition::integer("stock"))
                .constraint(
                    "discount_below_price",
                    &["price", "discount"],
                    Arc::new(DiscountBelowPrice),
                )
                .check(
                    "positive_price",
                    "price >= 0",
                    CodeTerm::new("product", "The price cannot be negative.", file!()),
                ),
        );
    }
}

struct ProductCodeModule;

impl Module for ProductCodeModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("product_code", "1.0.0", "Product codes").depends(&["product"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(
            ModelExtension::new("product.item")
                .field(FieldDefinition::char("code"))
                .check(
                    "stock_not_negative",
                    "stock >= 0",
                    CodeTerm::new("product_code", "Stock cannot go below zero.", file!()),
                ),
        );
        registry.constraint(
            "product.item",
            crisol_core::ConstraintDefinition::new(
                "code_without_spaces",
                &["code"],
                Arc::new(CodeWithoutSpaces),
            ),
        );
    }
}

fn validation_message(error: OrmError) -> String {
    match error {
        OrmError::Core(CrisolError::UserError(message)) => message,
        other => panic!("expected a validation error, got {other:?}"),
    }
}

#[tokio::test]
async fn rust_constraints_run_after_create_and_write() {
    let database = TestDatabase::synchronized(
        "orm2_constraints",
        &[&ProductModule, &ProductCodeModule],
        &["product", "product_code"],
    )
    .await;
    let mut environment = database.environment().await;
    let items = environment
        .create(
            "product.item",
            vec![
                FieldValues::new()
                    .with("name", "Chair")
                    .with("price", 100)
                    .with("discount", 10),
                FieldValues::new()
                    .with("name", "Table")
                    .with("price", 300)
                    .with("code", "TBL-1"),
            ],
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();

    let mut environment = database.environment().await;
    let error = environment
        .create(
            "product.item",
            vec![
                FieldValues::new()
                    .with("name", "Lamp")
                    .with("price", 10)
                    .with("discount", 20),
            ],
        )
        .await
        .unwrap_err();
    assert!(validation_message(error).starts_with("discount above price"));
    environment.rollback().await.unwrap();

    let mut environment = database.environment().await;
    let items = environment.browse("product.item", items.ids().to_vec());
    let error = items
        .write(&mut environment, FieldValues::new().with("discount", 150))
        .await
        .unwrap_err();
    assert!(validation_message(error).starts_with("discount above price"));
    environment.rollback().await.unwrap();

    let mut environment = database.environment().await;
    let error = items
        .write(&mut environment, FieldValues::new().with("code", "A B"))
        .await
        .unwrap_err();
    assert_eq!(validation_message(error), "`A B` has spaces");
    environment.rollback().await.unwrap();
}

#[tokio::test]
async fn constraints_skip_writes_to_unrelated_fields() {
    let database =
        TestDatabase::synchronized("orm2_constraint_skip", &[&ProductModule], &["product"]).await;
    let mut environment = database.environment().await;
    let items = environment
        .create(
            "product.item",
            vec![FieldValues::new().with("name", "Chair").with("price", 5)],
        )
        .await
        .unwrap();
    let before = environment.query_count();
    items
        .write(&mut environment, FieldValues::new().with("name", "Sofa"))
        .await
        .unwrap();
    assert!(
        environment.query_count() - before <= 1,
        "only the UPDATE runs"
    );
    environment.commit().await.unwrap();
}

#[tokio::test]
async fn sql_checks_become_validation_errors() {
    let database = TestDatabase::synchronized(
        "orm2_checks",
        &[&ProductModule, &ProductCodeModule],
        &["product_code"],
    )
    .await;
    let mut environment = database.environment().await;
    let error = environment
        .create(
            "product.item",
            vec![FieldValues::new().with("name", "Chair").with("price", -1)],
        )
        .await
        .unwrap_err();
    assert_eq!(validation_message(error), "The price cannot be negative.");
    environment.rollback().await.unwrap();

    let mut environment = database.environment().await;
    let error = environment
        .create(
            "product.item",
            vec![FieldValues::new().with("name", "Chair").with("stock", -3)],
        )
        .await
        .unwrap_err();
    assert_eq!(validation_message(error), "Stock cannot go below zero.");
    environment.rollback().await.unwrap();

    let mut environment = database.environment().await;
    let report = crisol_orm::SchemaSynchronizer::synchronize(&mut environment)
        .await
        .unwrap();
    assert_eq!(report.checks_added, 0, "checks are created once");
    environment.commit().await.unwrap();
}

#[tokio::test]
async fn constraints_on_unknown_fields_are_rejected() {
    struct BrokenModule;
    impl Module for BrokenModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new("broken", "1.0.0", "Broken")
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(
                ModelDefinition::new("broken.item", "Broken")
                    .field(FieldDefinition::char("name"))
                    .constraint("missing", &["nope"], Arc::new(CodeWithoutSpaces)),
            );
        }
    }
    let error = RegistryBuilder::build(&[&BrokenModule], &["broken".to_owned()])
        .err()
        .unwrap();
    assert!(error.to_string().contains("constraint `missing`"));
}
