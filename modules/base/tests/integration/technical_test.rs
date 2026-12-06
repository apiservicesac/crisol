use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_loader::{ExternalIdentifier, ExternalIdentifierStore, ViewArchService};
use crisol_orm::{Environment, SearchOptions};
use crisol_testkit::TestDatabase;
use crisol_views::XmlDocumentWriter;
use serde_json::json;

async fn field(environment: &mut Environment, model: &str, name: &str) -> FieldValues {
    let domain = Domain::condition("model", DomainOperator::Equal, json!(model)).and(
        Domain::condition("name", DomainOperator::Equal, json!(name)),
    );
    environment
        .search_read(
            "ir.model.fields",
            &domain,
            &[
                "store",
                "index",
                "on_delete",
                "relation_field",
                "relation_table",
                "column1",
                "column2",
                "related",
                "depends",
                "modules",
            ],
            &SearchOptions::new(),
        )
        .await
        .unwrap()
        .remove(0)
}

async fn resolved_form(environment: &mut Environment) -> String {
    XmlDocumentWriter::write(
        &ViewArchService::resolve(environment, "base.view_partner_form")
            .await
            .unwrap(),
    )
}

#[tokio::test]
async fn reflection_describes_storage_relations_and_views() {
    let database = TestDatabase::with_base("base_technical").await;
    let mut environment = database.environment().await;

    let tags = field(&mut environment, "res.partner", "category_id").await;
    assert_eq!(
        tags.get("relation_table"),
        Some(&Value::from("res_partner_res_partner_category_rel"))
    );
    assert_eq!(tags.get("column1"), Some(&Value::from("partner_id")));
    assert_eq!(tags.get("column2"), Some(&Value::from("category_id")));
    let children = field(&mut environment, "res.partner", "child_ids").await;
    assert_eq!(
        children.get("relation_field"),
        Some(&Value::from("parent_id"))
    );
    assert_eq!(children.get("store"), Some(&Value::Boolean(false)));
    let state = field(&mut environment, "res.partner", "state_id").await;
    assert_eq!(state.get("on_delete"), Some(&Value::from("restrict")));
    let parent_name = field(&mut environment, "res.partner", "parent_name").await;
    assert_eq!(
        parent_name.get("related"),
        Some(&Value::from("parent_id.name"))
    );
    assert_eq!(parent_name.get("store"), Some(&Value::Boolean(true)));
    let complete_name = field(&mut environment, "res.partner", "complete_name").await;
    assert_eq!(complete_name.get("index"), Some(&Value::Boolean(true)));
    assert!(
        complete_name
            .get("depends")
            .and_then(Value::as_text)
            .is_some_and(|depends| depends.contains("parent_name"))
    );
    assert_eq!(complete_name.get("modules"), Some(&Value::from("base")));

    let form = ExternalIdentifierStore::record_id(
        &mut environment,
        &ExternalIdentifier::parse("base.view_partner_form", "").unwrap(),
    )
    .await
    .unwrap();
    let rows = environment
        .browse("ir.ui.view", vec![form])
        .read(&mut environment, &["type", "mode", "active"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("type"), Some(&Value::from("form")));
    assert_eq!(rows[0].get("mode"), Some(&Value::from("primary")));

    let extension = environment
        .create(
            "ir.ui.view",
            vec![FieldValues::new()
                .with("name", "res.partner.form.extra")
                .with("model", "res.partner")
                .with("inherit_id", form)
                .with(
                    "arch_db",
                    "<field name=\"vat\" position=\"after\"><field name=\"ref\" string=\"Extra\"/></field>",
                )],
        )
        .await
        .unwrap();
    let rows = extension
        .read(&mut environment, &["type", "mode"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("mode"), Some(&Value::from("extension")));
    assert_eq!(rows[0].get("type"), Some(&Value::Null));
    assert!(
        resolved_form(&mut environment)
            .await
            .contains("string=\"Extra\"")
    );
    extension
        .write(&mut environment, FieldValues::new().with("active", false))
        .await
        .unwrap();
    assert!(
        !resolved_form(&mut environment)
            .await
            .contains("string=\"Extra\""),
        "archived extensions are not applied"
    );
}

#[tokio::test]
async fn installed_modules_carry_their_manifest() {
    let database = TestDatabase::with_base("base_modules").await;
    let mut environment = database.environment().await;
    let modules = environment
        .search_read(
            "ir.module.module",
            &Domain::condition("name", DomainOperator::Equal, json!("base")),
            &[
                "shortdesc",
                "author",
                "state",
                "latest_version",
                "category_id",
                "license",
            ],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    let base = &modules[0];
    assert_eq!(base.get("shortdesc"), Some(&Value::from("Base")));
    assert_eq!(base.get("author"), Some(&Value::from("Crisol")));
    assert_eq!(base.get("state"), Some(&Value::from("installed")));
    assert_eq!(
        base.get("license"),
        Some(&Value::from("Other OSI approved licence"))
    );
    let category = base.get("category_id").and_then(Value::as_integer).unwrap();
    let core = ExternalIdentifierStore::record_id(
        &mut environment,
        &ExternalIdentifier::parse("base.module_category_hidden_core", "").unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(
        category, core,
        "the category path becomes Odoo's identifiers"
    );
}
