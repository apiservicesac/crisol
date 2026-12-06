use crisol_core::{Domain, DomainOperator, ModuleManifest, Value};
use crisol_module_base::BaseModule;
use crisol_orm::{Module, RegistryBuilder, SearchOptions};
use crisol_testkit::TestDatabase;
use serde_json::json;

struct SalesModule;

impl Module for SalesModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("sales", "1.0.0", "Sales").depends(&["base"])
    }

    fn register(&self, _registry: &mut RegistryBuilder) {}
}

struct MarginModule;

impl Module for MarginModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("sales_margin", "1.0.0", "Margins").depends(&["sales"])
    }

    fn register(&self, _registry: &mut RegistryBuilder) {}
}

async fn module_id(environment: &mut crisol_orm::Environment, name: &str) -> (i64, Value) {
    let rows = environment
        .search_read(
            "ir.module.module",
            &Domain::condition("name", DomainOperator::Equal, json!(name)),
            &["state"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    let row = rows.first().expect("the module has a row");
    (
        row.get("id").and_then(Value::as_integer).unwrap(),
        row.get("state").cloned().unwrap(),
    )
}

#[tokio::test]
async fn apps_install_upgrade_and_uninstall_through_odoo_buttons() {
    let database = TestDatabase::installed_from_template(
        "base_sales_apps",
        "base_apps",
        &[&BaseModule, &SalesModule, &MarginModule],
        &["sales"],
    )
    .await;
    let mut environment = database.environment().await;
    let (margin, state) = module_id(&mut environment, "sales_margin").await;
    assert_eq!(
        state,
        Value::from("uninstalled"),
        "available modules are listed"
    );

    let action = environment
        .browse("ir.module.module", vec![margin])
        .call(&mut environment, "button_immediate_install", json!({}))
        .await
        .unwrap();
    assert_eq!(
        action,
        json!({ "type": "ir.actions.client", "tag": "reload" })
    );
    assert_eq!(
        module_id(&mut environment, "sales_margin").await.1,
        Value::from("to install")
    );

    let (sales, _) = module_id(&mut environment, "sales").await;
    environment
        .browse("ir.module.module", vec![sales])
        .call(&mut environment, "button_immediate_upgrade", json!({}))
        .await
        .unwrap();
    assert_eq!(
        module_id(&mut environment, "sales").await.1,
        Value::from("to upgrade")
    );

    let wizard = environment
        .browse("ir.module.module", vec![sales])
        .call(&mut environment, "button_uninstall_wizard", json!({}))
        .await
        .unwrap();
    assert_eq!(wizard["res_model"], "base.module.uninstall");
    assert_eq!(wizard["target"], "new");
    let wizard_id = wizard["res_id"].as_i64().unwrap();
    let rows = environment
        .browse("base.module.uninstall", vec![wizard_id])
        .read(&mut environment, &["impacted_module_ids"])
        .await
        .unwrap();
    assert_eq!(
        rows[0].get("impacted_module_ids"),
        Some(&Value::Ids(vec![sales]))
    );
    environment
        .browse("base.module.uninstall", vec![wizard_id])
        .call(&mut environment, "action_uninstall", json!({}))
        .await
        .unwrap();
    assert_eq!(
        module_id(&mut environment, "sales").await.1,
        Value::from("to remove")
    );

    let (base, _) = module_id(&mut environment, "base").await;
    assert!(
        environment
            .browse("ir.module.module", vec![base])
            .call(&mut environment, "button_uninstall_wizard", json!({}))
            .await
            .is_err(),
        "base stays"
    );
}

#[tokio::test]
async fn base_is_an_application_so_the_apps_filter_lists_it() {
    let database = TestDatabase::with_base("base_apps_application").await;
    let mut environment = database.environment().await;
    let applications = environment
        .search_read(
            "ir.module.module",
            &Domain::condition("application", DomainOperator::Equal, json!(true)),
            &["name"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert!(
        applications
            .iter()
            .any(|row| row.get("name") == Some(&Value::from("base")))
    );
}

struct InvoicingModule;

impl Module for InvoicingModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("invoicing", "1.0.0", "Invoicing")
            .depends(&["base"])
            .application()
    }

    fn register(&self, _registry: &mut RegistryBuilder) {}
}

struct InvoicingExtrasModule;

impl Module for InvoicingExtrasModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("invoicing_extras", "1.0.0", "Invoicing extras").depends(&["invoicing"])
    }

    fn register(&self, _registry: &mut RegistryBuilder) {}
}

#[tokio::test]
async fn the_uninstall_wizard_lists_applications_unless_show_all() {
    let database = TestDatabase::installed(
        "base_uninstall_show_all",
        &[&BaseModule, &InvoicingModule, &InvoicingExtrasModule],
        &["invoicing_extras"],
    )
    .await;
    let mut environment = database.environment().await;
    let (invoicing, _) = module_id(&mut environment, "invoicing").await;
    let (extras, _) = module_id(&mut environment, "invoicing_extras").await;
    let wizard = environment
        .browse("ir.module.module", vec![invoicing])
        .call(&mut environment, "button_uninstall_wizard", json!({}))
        .await
        .unwrap();
    let wizard = environment.browse(
        "base.module.uninstall",
        vec![wizard["res_id"].as_i64().unwrap()],
    );
    let impacted =
        |rows: Vec<crisol_core::FieldValues>| rows[0].get("impacted_module_ids").cloned();
    assert_eq!(
        impacted(
            wizard
                .read(&mut environment, &["impacted_module_ids", "show_all"])
                .await
                .unwrap()
        ),
        Some(Value::Ids(vec![invoicing])),
        "an application to uninstall shows the applications that go"
    );
    let changes = environment
        .onchange(
            "base.module.uninstall",
            crisol_core::FieldValues::new()
                .with("module_ids", Value::Ids(vec![invoicing]))
                .with("show_all", true),
            Some("show_all"),
        )
        .await
        .unwrap();
    assert_eq!(
        changes.get("impacted_module_ids"),
        Some(&Value::Ids(vec![invoicing, extras])),
        "Show All adds the technical modules"
    );

    let technical = environment
        .browse("ir.module.module", vec![extras])
        .call(&mut environment, "button_uninstall_wizard", json!({}))
        .await
        .unwrap();
    let rows = environment
        .browse(
            "base.module.uninstall",
            vec![technical["res_id"].as_i64().unwrap()],
        )
        .read(&mut environment, &["show_all", "impacted_module_ids"])
        .await
        .unwrap();
    assert_eq!(
        (rows[0].get("show_all"), rows[0].get("impacted_module_ids")),
        (Some(&Value::Boolean(true)), Some(&Value::Ids(vec![extras]))),
        "a technical module to uninstall shows everything"
    );
}
