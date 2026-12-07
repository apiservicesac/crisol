use crisol_core::{Domain, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_orm::SearchOptions;
use crisol_testkit::TestDatabase;
use serde_json::json;

/// Changes reach `audit.log` whatever path makes them (here the ORM, as a
/// job or another module would), but installing modules does not.
#[tokio::test]
async fn every_path_is_audited_but_installation() {
    let database = TestDatabase::with_modules("base_audit_paths", &[&BaseModule]).await;
    let mut environment = database.company_environment().await.with_user(1);
    let installed = environment
        .search_count("audit.log", &Domain::all())
        .await
        .unwrap();
    assert_eq!(installed, 0, "installing base leaves no audit entry");
    let partner = environment
        .create("res.partner", vec![FieldValues::new().with("name", "Acme")])
        .await
        .unwrap();
    partner
        .write(&mut environment, FieldValues::new().with("city", "Lima"))
        .await
        .unwrap();
    partner.unlink(&mut environment).await.unwrap();
    let entries = environment
        .search_read(
            "audit.log",
            &Domain::equal("model", json!("res.partner")),
            &["operation", "user_id", "changes"],
            &SearchOptions::new().order("id"),
        )
        .await
        .unwrap();
    let operations: Vec<&str> = entries
        .iter()
        .filter_map(|entry| entry.get("operation").and_then(Value::as_text))
        .collect();
    assert_eq!(operations, ["create", "write", "unlink"]);
    assert_eq!(entries[0].get("user_id"), Some(&Value::Integer(1)));
    assert_eq!(
        entries[1].get("changes"),
        Some(&Value::Json(
            json!({ "city": { "old": false, "new": "Lima" } })
        ))
    );
}
