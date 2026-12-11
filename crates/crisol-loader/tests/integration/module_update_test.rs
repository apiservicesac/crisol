use crisol_orm::SearchOptions;
use std::sync::Arc;

use crisol_core::{Domain, FieldDefinition, ModelDefinition, ModuleManifest, OnDelete, Value};
use crisol_loader::{ExternalIdentifier, ExternalIdentifierStore, ModuleInstaller};
use crisol_module_base::BaseModule;
use crisol_orm::{Environment, Module, ModuleDataFile, RegistryBuilder};
use crisol_testkit::DisposableDatabase;
use sqlx::PgPool;

struct CatalogModule {
    data: &'static str,
}

impl Module for CatalogModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("catalog", "1.0.0", "Catalog").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry
            .model(ModelDefinition::new("catalog.tag", "Tag").field(FieldDefinition::char("name")));
        registry.model(
            ModelDefinition::new("catalog.item", "Item")
                .field(FieldDefinition::char("name"))
                .field(
                    FieldDefinition::many2one("tag_id", "catalog.tag")
                        .on_delete(OnDelete::Restrict),
                ),
        );
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![ModuleDataFile::new("data/catalog.xml", self.data)]
    }
}

async fn install(pool: &PgPool, module: &CatalogModule) -> crisol_loader::InstallReport {
    let modules: Vec<&dyn Module> = vec![&BaseModule, module];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["catalog".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry, pool).await.unwrap();
    let report = ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    environment.commit().await.unwrap();
    report
}

async fn open_environment(pool: &PgPool, module: &CatalogModule) -> Environment {
    let modules: Vec<&dyn Module> = vec![&BaseModule, module];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["catalog".to_owned()]).unwrap());
    Environment::begin(registry, pool).await.unwrap()
}

async fn record_of(environment: &mut Environment, xml_id: &str) -> Option<i64> {
    let identifier = ExternalIdentifier::parse(xml_id, "catalog").unwrap();
    ExternalIdentifierStore::lookup(environment, &identifier)
        .await
        .unwrap()
        .map(|(_, record_id, _)| record_id)
}

#[tokio::test]
async fn an_empty_many2one_in_a_data_file_clears_the_link() {
    let database = DisposableDatabase::create("loader_empty_many2one").await;
    let pool = database.pool.clone();
    let first = CatalogModule {
        data: r#"<crisol>
            <record id="menu_root" model="ir.ui.menu"><field name="name">Catalog</field></record>
            <record id="menu_items" model="ir.ui.menu">
                <field name="name">Items</field>
                <field name="parent_id" ref="menu_root"/>
            </record>
        </crisol>"#,
    };
    install(&pool, &first).await;
    let second = CatalogModule {
        data: r#"<crisol>
            <record id="menu_root" model="ir.ui.menu"><field name="name">Catalog</field></record>
            <record id="menu_items" model="ir.ui.menu">
                <field name="name">Items</field>
                <field name="parent_id"/>
            </record>
        </crisol>"#,
    };
    install(&pool, &second).await;
    let mut environment = open_environment(&pool, &second).await;
    let items = record_of(&mut environment, "menu_items").await.unwrap();
    let rows = environment
        .browse("ir.ui.menu", vec![items])
        .read(&mut environment, &["parent_id"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("parent_id"), Some(&Value::Null));
}

#[tokio::test]
async fn an_update_deletes_the_records_a_module_no_longer_ships() {
    let database = DisposableDatabase::create("loader_orphans").await;
    let pool = database.pool.clone();
    let first = CatalogModule {
        data: r#"<crisol>
            <record id="menu_root" model="ir.ui.menu"><field name="name">Catalog</field></record>
            <record id="menu_items" model="ir.ui.menu">
                <field name="name">Items</field>
                <field name="parent_id" ref="menu_root"/>
            </record>
            <record id="menu_tags" model="ir.ui.menu">
                <field name="name">Tags</field>
                <field name="parent_id" ref="menu_root"/>
            </record>
            <record id="tag_used" model="catalog.tag"><field name="name">Used</field></record>
            <record id="item_kept" model="catalog.item">
                <field name="name">Kept</field>
                <field name="tag_id" ref="tag_used"/>
            </record>
            <data noupdate="1">
                <record id="tag_customized" model="catalog.tag"><field name="name">Mine</field></record>
            </data>
        </crisol>"#,
    };
    install(&pool, &first).await;
    let mut environment = open_environment(&pool, &first).await;
    let tags_menu = record_of(&mut environment, "menu_tags").await.unwrap();
    let customized = record_of(&mut environment, "tag_customized").await.unwrap();
    environment.rollback().await.unwrap();

    let second = CatalogModule {
        data: r#"<crisol>
            <record id="menu_root" model="ir.ui.menu"><field name="name">Catalog</field></record>
            <record id="menu_items" model="ir.ui.menu">
                <field name="name">Items</field>
                <field name="parent_id" ref="menu_root"/>
            </record>
            <record id="item_kept" model="catalog.item"><field name="name">Kept</field></record>
        </crisol>"#,
    };
    let report = install(&pool, &second).await;
    assert_eq!(report.orphans_removed, ["catalog.menu_tags"]);
    let [(kept, reason)] = report.orphans_kept.as_slice() else {
        panic!("one record kept: {:?}", report.orphans_kept);
    };
    assert_eq!(kept, "catalog.tag_used");
    assert!(!reason.is_empty());

    let mut environment = open_environment(&pool, &second).await;
    assert_eq!(record_of(&mut environment, "menu_tags").await, None);
    assert!(record_of(&mut environment, "menu_items").await.is_some());
    assert!(
        record_of(&mut environment, "tag_used").await.is_some(),
        "a refused deletion keeps its identifier"
    );
    assert_eq!(
        record_of(&mut environment, "tag_customized").await,
        Some(customized)
    );
    let tags_domain = Domain::equal("id", serde_json::json!(tags_menu));
    assert_eq!(
        environment
            .search_count("ir.ui.menu", &tags_domain, &SearchOptions::new())
            .await
            .unwrap(),
        0
    );
    assert!(
        record_of(&mut environment, "base.action_partners")
            .await
            .is_some(),
        "base keeps its records"
    );
    assert!(
        record_of(&mut environment, "model_catalog_tag")
            .await
            .is_some(),
        "reflection is not an orphan"
    );
}

#[tokio::test]
async fn a_record_another_module_also_names_survives_when_one_drops_it() {
    let database = DisposableDatabase::create("loader_shared_identifier").await;
    let pool = database.pool.clone();
    let first = CatalogModule {
        data: r#"<crisol>
            <record id="menu_shared" model="ir.ui.menu"><field name="name">Shared</field></record>
        </crisol>"#,
    };
    install(&pool, &first).await;
    let mut environment = open_environment(&pool, &first).await;
    let shared = record_of(&mut environment, "menu_shared").await.unwrap();
    let other = ExternalIdentifier::parse("studio.menu_shared_too", "studio").unwrap();
    ExternalIdentifierStore::register(&mut environment, &other, "ir.ui.menu", shared, false)
        .await
        .unwrap();
    environment.commit().await.unwrap();

    let second = CatalogModule {
        data: "<crisol></crisol>",
    };
    let report = install(&pool, &second).await;
    assert!(report.orphans_removed.is_empty(), "{report:?}");
    let mut environment = open_environment(&pool, &second).await;
    assert_eq!(record_of(&mut environment, "menu_shared").await, None);
    let menus = environment
        .search_count(
            "ir.ui.menu",
            &Domain::equal("id", serde_json::json!(shared)),
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(
        menus, 1,
        "a module not updated (a customization) still names the record"
    );
}

#[tokio::test]
async fn a_failing_install_leaves_nothing_behind() {
    let database = DisposableDatabase::create("loader_failed_install").await;
    let pool = database.pool.clone();
    let broken = CatalogModule {
        data: r#"<crisol>
            <record id="tag_first" model="catalog.tag"><field name="name">First</field></record>
            <record id="item_broken" model="catalog.item">
                <field name="name">Broken</field>
                <field name="tag_id" ref="tag_that_does_not_exist"/>
            </record>
        </crisol>"#,
    };
    let modules: Vec<&dyn Module> = vec![&BaseModule, &broken];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["catalog".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry, &pool).await.unwrap();
    assert!(
        ModuleInstaller::install(&mut environment, &modules)
            .await
            .is_err()
    );
    environment.rollback().await.unwrap();

    let mut connection = pool.acquire().await.unwrap();
    let tables: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.tables WHERE table_name IN ('catalog_tag', 'ir_model_data')",
    )
    .fetch_one(&mut *connection)
    .await
    .unwrap();
    assert_eq!(
        tables, 0,
        "the schema, the data and the reflection roll back together"
    );
}
