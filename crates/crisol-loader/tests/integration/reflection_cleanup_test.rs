use crisol_orm::SearchOptions;
use std::sync::Arc;

use crisol_core::{Domain, FieldDefinition, ModelDefinition, ModuleManifest};
use crisol_loader::{InstallReport, ModuleInstaller};
use crisol_module_base::BaseModule;
use crisol_orm::sql::SqlStatement;
use crisol_orm::{Environment, ExternalIdentifierRecord, Module, RegistryBuilder};
use crisol_testkit::DisposableDatabase;
use serde_json::json;
use sqlx::{PgPool, Row};

struct ShopModule {
    second: bool,
}

impl Module for ShopModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("shop", "1.0.0", "Shop").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        let states: &[(&str, &str)] = match self.second {
            false => &[("draft", "Draft"), ("done", "Done"), ("lost", "Lost")],
            true => &[("draft", "Draft"), ("done", "Done")],
        };
        let order = ModelDefinition::new("shop.order", "Order")
            .field(FieldDefinition::char("name"))
            .field(FieldDefinition::selection("state", states));
        let order = match self.second {
            false => order.field(FieldDefinition::char("legacy_code")),
            true => order,
        };
        registry.model(order);
        if !self.second {
            registry.model(
                ModelDefinition::new("shop.log", "Log").field(FieldDefinition::char("name")),
            );
        }
    }
}

async fn install(pool: &PgPool, module: &ShopModule) -> InstallReport {
    let modules: Vec<&dyn Module> = vec![&BaseModule, module];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["shop".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry, pool).await.unwrap();
    let report = ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    environment.commit().await.unwrap();
    report
}

async fn count(environment: &mut Environment, model: &str, domain: serde_json::Value) -> i64 {
    environment
        .search_count(
            model,
            &crisol_core::DomainParser::parse(&domain).unwrap(),
            &SearchOptions::new(),
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn models_fields_and_options_that_left_the_code_leave_the_reflection() {
    let database = DisposableDatabase::create("loader_reflection_cleanup").await;
    let pool = database.pool.clone();
    install(&pool, &ShopModule { second: false }).await;
    let report = install(&pool, &ShopModule { second: true }).await;
    assert!(report.reflection_removed >= 4, "{report:?}");
    assert!(report.orphans_kept.is_empty(), "{report:?}");

    let module = ShopModule { second: true };
    let modules: Vec<&dyn Module> = vec![&BaseModule, &module];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["shop".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry, &pool).await.unwrap();
    assert_eq!(
        count(
            &mut environment,
            "ir.model",
            json!([["model", "=", "shop.log"]])
        )
        .await,
        0
    );
    assert_eq!(
        count(
            &mut environment,
            "ir.model.fields",
            json!([["model", "=", "shop.log"]])
        )
        .await,
        0
    );
    assert_eq!(
        count(
            &mut environment,
            "ir.model.fields",
            json!([["name", "=", "legacy_code"]])
        )
        .await,
        0
    );
    assert_eq!(
        count(
            &mut environment,
            "ir.model.fields.selection",
            json!([
                ["value", "=", "lost"],
                ["field_id.model", "=", "shop.order"]
            ])
        )
        .await,
        0
    );
    assert_eq!(
        count(
            &mut environment,
            "ir.model.fields.selection",
            json!([
                ["value", "=", "done"],
                ["field_id.model", "=", "shop.order"]
            ])
        )
        .await,
        1
    );
    assert_eq!(
        environment
            .search_count(
                ExternalIdentifierRecord::NAME,
                &Domain::equal("name", json!("model_shop_log")),
                &SearchOptions::new(),
            )
            .await
            .unwrap(),
        0
    );
    let table = environment
        .fetch_all(SqlStatement::without_parameters(
            "SELECT to_regclass('shop_log') IS NOT NULL".to_owned(),
        ))
        .await
        .unwrap();
    assert!(table[0].get::<bool, _>(0), "the table and its data stay");
}
