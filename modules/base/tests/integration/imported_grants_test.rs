use crisol_core::{Domain, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_base::migrations::MarkImportedGrants;
use crisol_orm::{ModuleMigration, SearchOptions};
use crisol_testkit::TestDatabase;
use serde_json::json;

#[tokio::test]
async fn the_migration_marks_grants_imported_before_the_marker_field() {
    let database = TestDatabase::with_modules("base_imported_grants", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let notes = [
        ("Partners access", "Imported from Legacy ir.model.access"),
        (
            "Own partners",
            "Imported from Legacy ir.rule; inactive: `time` cannot be translated",
        ),
        ("Countries", "Imported from Legacy ir.access"),
        ("Hand made", "Imported from a spreadsheet"),
    ];
    let rows = notes
        .iter()
        .map(|(name, note)| {
            FieldValues::new()
                .with("name", *name)
                .with("model", "res.partner")
                .with("operations", "read")
                .with("note", *note)
        })
        .collect();
    environment.create("crisol.grant", rows).await.unwrap();

    MarkImportedGrants.post(&mut environment).await.unwrap();

    let grants = environment
        .search_read(
            "crisol.grant",
            &Domain::is_in("name", json!(notes.map(|(name, _)| name))),
            &["name", "imported_from", "note"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    let marked = |name: &str| {
        let grant = grants
            .iter()
            .find(|grant| grant.get("name") == Some(&Value::from(name)))
            .unwrap();
        (
            grant.get("imported_from").cloned().unwrap_or(Value::Null),
            grant.get("note").cloned().unwrap_or(Value::Null),
        )
    };
    assert_eq!(
        marked("Partners access"),
        (Value::from("model_access"), Value::Null)
    );
    assert_eq!(
        marked("Own partners"),
        (
            Value::from("record_rule"),
            Value::from("Inactive: `time` cannot be translated")
        )
    );
    assert_eq!(marked("Countries"), (Value::from("access"), Value::Null));
    assert_eq!(
        marked("Hand made"),
        (Value::Null, Value::from("Imported from a spreadsheet"))
    );
}
