use std::sync::Arc;

use crisol_core::{ExternalIdentifier, FieldDefinition, ModelDefinition, ModuleManifest, Value};
use crisol_loader::ModuleInstaller;
use crisol_module_base::BaseModule;
use crisol_orm::{Environment, ExternalIdentifierStore, Module, ModuleDataFile, RegistryBuilder};
use crisol_testkit::DisposableDatabase;

struct CountryDataModule;

impl Module for CountryDataModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("country_data", "1.0.0", "Countries").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("test.country", "Country")
                .field(FieldDefinition::char("name").translate().required())
                .field(FieldDefinition::char("code")),
        );
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![ModuleDataFile::new(
            "data/countries.xml",
            r#"<crisol>
    <record id="pe" model="test.country">
        <field name="name">Peru</field>
        <field name="name" lang="es">Perú</field>
        <field name="name" lang="pt_BR">Peru (pt)</field>
        <field name="code">PE</field>
    </record>
</crisol>"#,
        )]
    }
}

#[tokio::test]
async fn data_files_load_translations_of_record_values() {
    let database = DisposableDatabase::create("loader_translations").await;
    let pool = database.pool.clone();
    let modules: Vec<&dyn Module> = vec![&BaseModule, &CountryDataModule];
    let registry =
        Arc::new(RegistryBuilder::build(&modules, &["country_data".to_owned()]).unwrap());
    for _ in 0..2 {
        let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
        ModuleInstaller::install(&mut environment, &modules)
            .await
            .unwrap();
        assert_eq!(
            environment.context().language(),
            "en_US",
            "the language is restored"
        );
        environment.commit().await.unwrap();
    }

    let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
    let identifier = ExternalIdentifier::from_static("country_data.pe");
    let id = environment
        .reference(&identifier.to_string())
        .await
        .unwrap();
    for (language, expected) in [
        ("en_US", "Peru"),
        ("es_PE", "Perú"),
        ("es", "Perú"),
        ("pt_BR", "Peru (pt)"),
        ("de_DE", "Peru"),
    ] {
        environment.context_mut().set_language(language);
        let row = &environment
            .browse("test.country", vec![id])
            .read(&mut environment, &["name"])
            .await
            .unwrap()[0];
        assert_eq!(row.get("name"), Some(&Value::from(expected)), "{language}");
    }
}

#[test]
fn lang_is_refused_on_references() {
    let parsed = crisol_views::DataFileParser::parse(
        r#"<crisol><record id="x" model="m"><field name="a" ref="b" lang="es"/></record></crisol>"#,
    );
    assert!(parsed.is_err());
}

struct NoupdateModule;

impl Module for NoupdateModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("noupdate_data", "1.0.0", "Noupdate").depends(&["base"])
    }

    fn register(&self, _registry: &mut RegistryBuilder) {}

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![ModuleDataFile::new(
            "data/partners.xml",
            r#"<crisol><data noupdate="1">
    <record id="customer" model="res.partner">
        <field name="name">Default customer</field>
    </record>
</data></crisol>"#,
        )]
    }
}

#[tokio::test]
async fn noupdate_records_are_created_once_and_kept() {
    let database = DisposableDatabase::create("loader_noupdate").await;
    let pool = database.pool.clone();
    let modules: Vec<&dyn Module> = vec![&BaseModule, &NoupdateModule];
    let registry =
        Arc::new(RegistryBuilder::build(&modules, &["noupdate_data".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
    ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    let identifier = ExternalIdentifier::from_static("noupdate_data.customer");
    let customer = ExternalIdentifierStore::lookup(&mut environment, &identifier)
        .await
        .unwrap()
        .unwrap();
    assert!(customer.noupdate);
    environment
        .browse("res.partner", vec![customer.res_id])
        .write(
            &mut environment,
            crisol_core::FieldValues::new().with("name", "Renamed by the user"),
        )
        .await
        .unwrap();
    ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    let row = &environment
        .browse("res.partner", vec![customer.res_id])
        .read(&mut environment, &["name"])
        .await
        .unwrap()[0];
    assert_eq!(row.get("name"), Some(&Value::from("Renamed by the user")));
}
