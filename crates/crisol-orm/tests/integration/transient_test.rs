use crate::support::TestDatabase;
use crisol_core::{FieldDefinition, FieldValues, ModelDefinition, ModuleManifest};
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, Module, RegistryBuilder, TransientVacuum};
use sqlx::Row;

struct WizardModule;

impl Module for WizardModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("wizard", "1.0.0", "Wizards")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("export.wizard", "Export wizard")
                .transient()
                .field(FieldDefinition::char("name")),
        );
        registry
            .model(ModelDefinition::new("res.note", "Note").field(FieldDefinition::char("name")));
    }
}

async fn age(environment: &mut Environment, table: &str) {
    environment
        .execute(SqlStatement::new(
            format!("UPDATE \"{table}\" SET \"write_date\" = now() - interval '2 hours'"),
            SqlParameters::new(),
        ))
        .await
        .unwrap();
}

async fn count(environment: &mut Environment, table: &str) -> i64 {
    let rows = environment
        .fetch_all(SqlStatement::new(
            format!("SELECT count(*) FROM \"{table}\""),
            SqlParameters::new(),
        ))
        .await
        .unwrap();
    rows[0].get(0)
}

#[tokio::test]
async fn creating_transient_records_deletes_the_old_ones() {
    let database =
        TestDatabase::synchronized("orm2_transient", &[&WizardModule], &["wizard"]).await;
    let registry = database.registry.clone();
    assert!(registry.model("export.wizard").unwrap().is_transient());
    assert!(!registry.model("res.note").unwrap().is_transient());

    let mut environment = database.environment().await;
    environment
        .create(
            "export.wizard",
            vec![FieldValues::new().with("name", "old")],
        )
        .await
        .unwrap();
    environment
        .create("res.note", vec![FieldValues::new().with("name", "old")])
        .await
        .unwrap();
    age(&mut environment, "export_wizard").await;
    age(&mut environment, "res_note").await;
    environment
        .create(
            "export.wizard",
            vec![FieldValues::new().with("name", "new")],
        )
        .await
        .unwrap();
    assert_eq!(count(&mut environment, "export_wizard").await, 1);
    assert_eq!(count(&mut environment, "res_note").await, 1);

    age(&mut environment, "export_wizard").await;
    assert_eq!(
        TransientVacuum::vacuum_all(&mut environment).await.unwrap(),
        1
    );
    assert_eq!(count(&mut environment, "export_wizard").await, 0);
    assert_eq!(count(&mut environment, "res_note").await, 1);
}
