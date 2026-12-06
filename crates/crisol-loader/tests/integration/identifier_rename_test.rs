use std::sync::Arc;

use crisol_core::{FieldDefinition, ModelDefinition, ModuleManifest, OnDelete, Value};
use crisol_loader::{ExternalIdentifier, ExternalIdentifierStore, InstallReport, ModuleInstaller};
use crisol_module_base::BaseModule;
use crisol_orm::{Environment, Module, ModuleDataFile, RegistryBuilder};
use crisol_testkit::DisposableDatabase;
use sqlx::PgPool;

/// A module that renames the identifiers of its records between versions.
struct RenamingModule {
    data: &'static str,
    renames: Option<&'static str>,
}

impl Module for RenamingModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("atlas", "1.0.0", "Atlas").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("atlas.region", "Region").field(FieldDefinition::char("name")),
        );
        registry.model(
            ModelDefinition::new("atlas.office", "Office")
                .field(FieldDefinition::char("name"))
                .field(
                    FieldDefinition::many2one("region_id", "atlas.region")
                        .on_delete(OnDelete::Restrict),
                ),
        );
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![ModuleDataFile::new("data/atlas.xml", self.data)]
    }

    fn renamed_identifiers(&self) -> Vec<ModuleDataFile> {
        self.renames
            .map(|content| ModuleDataFile::new("migrations/renamed_identifiers.csv", content))
            .into_iter()
            .collect()
    }
}

async fn install(pool: &PgPool, module: &RenamingModule) -> InstallReport {
    let modules: Vec<&dyn Module> = vec![&BaseModule, module];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["atlas".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry, pool).await.unwrap();
    let report = ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    environment.commit().await.unwrap();
    report
}

async fn record_of(environment: &mut Environment, xml_id: &str) -> Option<i64> {
    let identifier = ExternalIdentifier::parse(xml_id, "atlas").unwrap();
    ExternalIdentifierStore::lookup(environment, &identifier)
        .await
        .unwrap()
        .map(|(_, record_id, _)| record_id)
}

#[tokio::test]
async fn a_renamed_identifier_keeps_its_record_and_the_links_to_it() {
    let database = DisposableDatabase::create("loader_identifier_rename").await;
    let pool = database.pool.clone();
    let first = RenamingModule {
        data: r#"<crisol>
            <record id="region_north" model="atlas.region"><field name="name">North</field></record>
            <record id="region_south" model="atlas.region"><field name="name">South</field></record>
        </crisol>"#,
        renames: None,
    };
    install(&pool, &first).await;
    let modules: Vec<&dyn Module> = vec![&BaseModule, &first];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["atlas".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
    let north = record_of(&mut environment, "region_north").await.unwrap();
    let south = record_of(&mut environment, "region_south").await.unwrap();
    let office = environment
        .create(
            "atlas.office",
            vec![
                crisol_core::FieldValues::new()
                    .with("name", "Head office")
                    .with("region_id", north),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    environment.commit().await.unwrap();

    let second = RenamingModule {
        data: r#"<crisol>
            <record id="n" model="atlas.region"><field name="name">Northern region</field></record>
            <record id="region_south" model="atlas.region"><field name="name">South</field></record>
        </crisol>"#,
        renames: Some("old_id,new_id\natlas.region_north,atlas.n\nregion_missing,atlas.missing\n"),
    };
    let report = install(&pool, &second).await;
    assert_eq!(report.identifiers_renamed, 1);
    assert!(
        report.orphans_removed.is_empty(),
        "{:?}",
        report.orphans_removed
    );
    assert!(report.orphans_kept.is_empty(), "{:?}", report.orphans_kept);

    let mut environment = Environment::begin(registry, &pool).await.unwrap();
    assert_eq!(record_of(&mut environment, "n").await, Some(north));
    assert_eq!(record_of(&mut environment, "region_north").await, None);
    assert_eq!(
        record_of(&mut environment, "region_south").await,
        Some(south)
    );
    let rows = environment
        .browse("atlas.office", vec![office])
        .read(&mut environment, &["region_id"])
        .await
        .unwrap();
    assert_eq!(
        rows[0].get("region_id").and_then(Value::as_integer),
        Some(north)
    );
    let regions = environment
        .browse("atlas.region", vec![north])
        .read(&mut environment, &["name"])
        .await
        .unwrap();
    assert_eq!(
        regions[0].get("name"),
        Some(&Value::from("Northern region"))
    );

    let report = install(&pool, &second).await;
    assert_eq!(
        report.identifiers_renamed, 0,
        "renaming twice changes nothing"
    );
}
