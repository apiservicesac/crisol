use std::sync::Arc;

use crate::support::{SalesModule, TestDatabase};
use crisol_core::{Domain, FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Value};
use crisol_orm::{Environment, Module, RegistryBuilder, SchemaSynchronizer, SearchOptions};

#[tokio::test]
async fn schema_synchronization_is_idempotent() {
    let database = TestDatabase::synchronized("schema", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let report = SchemaSynchronizer::synchronize(&mut environment)
        .await
        .unwrap();
    assert!(report.is_unchanged(), "second run changed: {report:?}");
}

#[tokio::test]
async fn create_read_write_unlink() {
    let database = TestDatabase::synchronized("crud", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let partners = environment
        .create(
            "test.partner",
            vec![
                FieldValues::new().with("name", "Acme").with("city", "Lima"),
                FieldValues::new().with("name", "Beta"),
            ],
        )
        .await
        .unwrap();
    assert_eq!(partners.len(), 2);
    let rows = partners
        .read(&mut environment, &["name", "city", "active"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("city"), Some(&Value::from("Lima")));
    assert_eq!(rows[1].get("city"), Some(&Value::Null));
    assert_eq!(
        rows[1].get("active"),
        Some(&Value::Boolean(true)),
        "default applied"
    );

    partners
        .write(&mut environment, FieldValues::new().with("city", "Cusco"))
        .await
        .unwrap();
    let in_cusco = environment
        .search_count(
            "test.partner",
            &Domain::equal("city", "Cusco".into()),
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(in_cusco, 2);

    partners.unlink(&mut environment).await.unwrap();
    let left = environment
        .search("test.partner", &Domain::all(), &SearchOptions::new())
        .await
        .unwrap();
    assert!(left.is_empty());
}

#[tokio::test]
async fn validation_rejects_missing_required_and_bad_selection() {
    let database = TestDatabase::synchronized("validation", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    assert!(
        environment
            .create(
                "test.partner",
                vec![FieldValues::new().with("city", "Lima")]
            )
            .await
            .is_err()
    );
    let partner = environment
        .create(
            "test.partner",
            vec![FieldValues::new().with("name", "Acme")],
        )
        .await
        .unwrap();
    let bad_state = FieldValues::new()
        .with("name", "SO1")
        .with("partner_id", partner.ids()[0])
        .with("state", "shipped");
    assert!(
        environment
            .create("sale.order", vec![bad_state])
            .await
            .is_err()
    );
    let computed = FieldValues::new().with("amount_total", rust_decimal::Decimal::TEN);
    assert!(
        environment
            .browse("sale.order", vec![1])
            .write(&mut environment, computed)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn trigram_index_serves_ilike_searches() {
    use crisol_core::{FieldDefinition, ModelDefinition, ModuleManifest};
    use crisol_orm::{Module, RegistryBuilder};
    use sqlx::Row;

    struct SearchModule;
    impl Module for SearchModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new("search", "1.0.0", "Trigram test")
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(
                ModelDefinition::new("x.document", "Document")
                    .field(FieldDefinition::char("title").trigram_index()),
            );
        }
    }
    let database = TestDatabase::synchronized("trigram", &[&SearchModule], &["search"]).await;
    let rows = sqlx::query("SELECT indexdef FROM pg_indexes WHERE tablename = 'x_document'")
        .fetch_all(&database.pool)
        .await
        .unwrap();
    let definitions: Vec<String> = rows.iter().map(|row| row.get(0)).collect();
    assert!(
        definitions
            .iter()
            .any(|definition| definition.contains("gin_trgm_ops")),
        "{definitions:?}"
    );

    let mut environment = database.environment().await;
    let documents = (0..5000)
        .map(|index| FieldValues::new().with("title", format!("Invoice {index:05}")))
        .collect();
    environment.create("x.document", documents).await.unwrap();
    environment.commit().await.unwrap();
    let mut connection = database.pool.acquire().await.unwrap();
    sqlx::query("SET enable_seqscan = off")
        .execute(&mut *connection)
        .await
        .unwrap();
    let plan: Vec<String> =
        sqlx::query("EXPLAIN SELECT id FROM x_document WHERE title ILIKE '%oice 0421%'")
            .fetch_all(&mut *connection)
            .await
            .unwrap()
            .iter()
            .map(|row| row.get(0))
            .collect();
    assert!(
        plan.iter().any(|line| line.contains("Bitmap Index Scan")),
        "{plan:?}"
    );
}

#[tokio::test]
async fn a_field_that_is_no_longer_required_accepts_empty_values() {
    struct RequiredModule;
    impl Module for RequiredModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new("required", "1.0.0", "Required")
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(
                ModelDefinition::new("x.view", "View")
                    .field(FieldDefinition::char("name").required())
                    .field(FieldDefinition::char("model").required()),
            );
        }
    }
    struct OptionalModule;
    impl Module for OptionalModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new("optional", "1.0.0", "Optional")
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(
                ModelDefinition::new("x.view", "View")
                    .field(FieldDefinition::char("name").required())
                    .field(FieldDefinition::char("model")),
            );
        }
    }
    let database =
        TestDatabase::synchronized("schema_optional", &[&RequiredModule], &["required"]).await;
    let registry =
        Arc::new(RegistryBuilder::build(&[&OptionalModule], &["optional".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry, &database.pool).await.unwrap();
    let report = SchemaSynchronizer::synchronize(&mut environment)
        .await
        .unwrap();
    assert_eq!(report.columns_made_optional, ["x_view.model"]);
    let again = SchemaSynchronizer::synchronize(&mut environment)
        .await
        .unwrap();
    assert!(again.is_unchanged(), "second run changed: {again:?}");
    environment
        .create("x.view", vec![FieldValues::new().with("name", "template")])
        .await
        .unwrap();
}
