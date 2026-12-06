use crisol_core::{
    Domain, DomainOperator, FieldDefinition, FieldValues, ModelExtension, ModuleManifest, Value,
};
use crisol_module_base::BaseModule;
use crisol_module_base::services::{
    ConfigParameters, DefaultValues, GroupImplication, XmlReferences,
};
use crisol_orm::{Module, ModuleDataFile, RegistryBuilder, SearchOptions};
use crisol_testkit::TestDatabase;
use serde_json::json;

/// A module with one setting of each kind.
struct SalesModule;

impl Module for SalesModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("sales", "1.0.0", "Sales").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(
            ModelExtension::new("res.config.settings")
                .field(
                    FieldDefinition::integer("quotation_validity_days")
                        .config_parameter("sales.quotation_validity_days")
                        .default(30),
                )
                .field(
                    FieldDefinition::boolean("group_discount")
                        .implied_group("sales.group_discount"),
                )
                .field(FieldDefinition::char("default_city").default_model("res.partner"))
                .field(FieldDefinition::boolean("module_sales_margin")),
        );
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![ModuleDataFile::new(
            "security/sales_groups.xml",
            r#"<crisol><record id="group_discount" model="res.groups"><field name="name">Discounts</field></record></crisol>"#,
        )]
    }
}

/// Installed by the setting `module_sales_margin`; it brings `sales_reports`.
struct MarginModule;

impl Module for MarginModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("sales_margin", "1.0.0", "Margins").depends(&["sales_reports"])
    }

    fn register(&self, _registry: &mut RegistryBuilder) {}
}

struct ReportsModule;

impl Module for ReportsModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("sales_reports", "1.0.0", "Sales reports").depends(&["sales"])
    }

    fn register(&self, _registry: &mut RegistryBuilder) {}
}

#[tokio::test]
async fn execute_saves_each_kind_of_setting_where_odoo_does() {
    let database = TestDatabase::installed_from_template(
        "base_sales_settings",
        "base_settings",
        &[&BaseModule, &SalesModule, &MarginModule, &ReportsModule],
        &["sales"],
    )
    .await;
    let mut environment = database.environment().await;
    let company = environment
        .search(
            "res.company",
            &Domain::all(),
            &SearchOptions::new().limit(1),
        )
        .await
        .unwrap()
        .ids()[0];
    let mut environment = environment.with_companies(vec![company]);
    let current = environment
        .browse("res.config.settings", vec![])
        .call(&mut environment, "default_get", json!({}))
        .await
        .unwrap();
    assert_eq!(
        current["quotation_validity_days"],
        json!(30),
        "the field default while the parameter is unset"
    );
    assert_eq!(current["group_discount"], json!(false));
    assert_eq!(current["module_sales_margin"], json!(false));
    assert!(
        current.get("default_city").is_none(),
        "no stored default yet"
    );

    let plan = environment
        .browse("res.config.settings", vec![])
        .call(
            &mut environment,
            "module_changes",
            json!({ "install": ["sales_margin"], "uninstall": [] }),
        )
        .await
        .unwrap();
    assert_eq!(
        plan,
        json!({ "install": [
            { "name": "sales_margin", "summary": "Margins" },
            { "name": "sales_reports", "summary": "Sales reports" }
        ], "uninstall": [] })
    );
    let plan = environment
        .browse("res.config.settings", vec![])
        .call(
            &mut environment,
            "module_changes",
            json!({ "install": [], "uninstall": ["sales"] }),
        )
        .await
        .unwrap();
    assert_eq!(
        plan["uninstall"],
        json!([{ "name": "sales", "summary": "Sales" }])
    );

    let settings = environment
        .create(
            "res.config.settings",
            vec![
                FieldValues::new()
                    .with("quotation_validity_days", 15)
                    .with("group_discount", true)
                    .with("default_city", "Lima")
                    .with("module_sales_margin", true),
            ],
        )
        .await
        .unwrap();
    let action = settings
        .call(&mut environment, "execute", json!({}))
        .await
        .unwrap();
    assert_eq!(
        action,
        json!({ "type": "ir.actions.client", "tag": "reload" })
    );

    assert_eq!(
        ConfigParameters::get_int(&mut environment, "sales.quotation_validity_days")
            .await
            .unwrap(),
        Some(15)
    );
    let user_group = XmlReferences::record_id(&mut environment, "base.group_user")
        .await
        .unwrap();
    let discount = XmlReferences::record_id(&mut environment, "sales.group_discount")
        .await
        .unwrap();
    assert!(
        GroupImplication::all_implied(&mut environment, &[user_group])
            .await
            .unwrap()
            .contains(&discount)
    );
    assert_eq!(
        DefaultValues::get(&mut environment, "res.partner", "city", None, None)
            .await
            .unwrap(),
        Some(json!("Lima"))
    );
    let states = environment
        .search_read(
            "ir.module.module",
            &Domain::condition(
                "name",
                DomainOperator::In,
                json!(["sales_margin", "sales_reports"]),
            ),
            &["name", "state"],
            &SearchOptions::new().order("name"),
        )
        .await
        .unwrap();
    let states: Vec<(Value, Value)> = states
        .iter()
        .map(|row| {
            (
                row.get("name").cloned().unwrap(),
                row.get("state").cloned().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        states,
        [
            (Value::from("sales_margin"), Value::from("to install")),
            (Value::from("sales_reports"), Value::from("to install"))
        ]
    );

    let current = environment
        .browse("res.config.settings", vec![])
        .call(&mut environment, "default_get", json!({}))
        .await
        .unwrap();
    assert_eq!(current["group_discount"], json!(true));
    assert_eq!(current["default_city"], json!("Lima"));
    let switched_off = environment
        .create(
            "res.config.settings",
            vec![
                FieldValues::new()
                    .with("quotation_validity_days", 0)
                    .with("group_discount", false)
                    .with("default_city", "Lima"),
            ],
        )
        .await
        .unwrap();
    switched_off
        .call(&mut environment, "execute", json!({}))
        .await
        .unwrap();
    assert_eq!(
        ConfigParameters::get_int(&mut environment, "sales.quotation_validity_days")
            .await
            .unwrap(),
        None,
        "zero unsets it, as in Odoo"
    );
    assert!(
        !GroupImplication::all_implied(&mut environment, &[user_group])
            .await
            .unwrap()
            .contains(&discount)
    );
}

#[tokio::test]
async fn general_settings_count_users_languages_and_companies() {
    let database = TestDatabase::with_base("base_general_settings").await;
    let environment = database.environment().await;
    let mut environment = environment.with_companies(vec![1]);
    let peru = environment
        .search(
            "res.country",
            &Domain::condition("code", DomainOperator::Equal, json!("PE")),
            &SearchOptions::new(),
        )
        .await
        .unwrap()
        .ids()[0];
    environment
        .browse("res.company", vec![1])
        .write(
            &mut environment,
            FieldValues::new()
                .with("vat", "20123456789")
                .with("country_id", peru)
                .with("street", "Av. Arequipa 123")
                .with("city", "Lima")
                .with("zip", "15001"),
        )
        .await
        .unwrap();
    let current = environment
        .browse("res.config.settings", vec![])
        .call(&mut environment, "default_get", json!({}))
        .await
        .unwrap();
    assert_eq!(current["active_user_count"], json!(1), "the administrator");
    assert_eq!(current["company_count"], json!(1));
    assert_eq!(current["language_count"], json!(1));
    let informations = current["company_informations"].as_str().unwrap();
    assert!(
        informations.starts_with("Av. Arequipa 123\n15001 - Lima\nPeru\n")
            && informations.ends_with(": 20123456789"),
        "{informations}"
    );

    let settings = environment
        .create("res.config.settings", vec![FieldValues::new()])
        .await
        .unwrap();
    let rows = settings
        .read(&mut environment, &["company_id", "company_name"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("company_id"), Some(&Value::Integer(1)));
    assert_eq!(
        rows[0].get("company_name"),
        Some(&Value::from("My Company"))
    );
    let company = settings
        .call(&mut environment, "open_company", json!({}))
        .await
        .unwrap();
    assert_eq!(
        (company["res_model"].clone(), company["res_id"].clone()),
        (json!("res.company"), json!(1))
    );
    let default_group = XmlReferences::record_id(&mut environment, "base.default_user_group")
        .await
        .unwrap();
    let groups = settings
        .call(&mut environment, "open_new_user_default_groups", json!({}))
        .await
        .unwrap();
    assert_eq!(groups["res_id"], json!(default_group));
}
