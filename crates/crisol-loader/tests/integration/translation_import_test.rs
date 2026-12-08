use std::fmt::Write;
use std::sync::Arc;

use crisol_core::{FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Value};
use crisol_loader::{
    ExternalIdentifier, ExternalIdentifierStore, LanguageInstaller, ModuleInstaller,
    TranslationCatalog, TranslationOverwrite, ViewArchService,
};
use crisol_module_base::BaseModule;
use crisol_module_l10n_pe::L10nPeModule;
use crisol_orm::{Environment, Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};
use crisol_testkit::DisposableDatabase;
use crisol_views::XmlDocumentWriter;
use sqlx::Row;

/// Countries with names translated by `.po` files, one of them `noupdate`;
/// installing the module turns Spanish (Peru) on.
struct CountryPoModule;

impl CountryPoModule {
    const FORM_TERMS: &'static str = "model_terms:ir.ui.view,arch_db:country_po.view_country_form";

    /// Entries are `(reference, source, translation)`.
    fn po(language: &str, entries: &[(&str, &str, &str)]) -> String {
        let mut content = format!(
            "msgid \"\"\nmsgstr \"\"\n\"Language: {language}\\n\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n"
        );
        for (reference, source, translation) in entries {
            let _ = write!(
                content,
                "\n#. module: country_po\n#: {reference}\nmsgid \"{source}\"\nmsgstr \"{translation}\"\n"
            );
        }
        content
    }
}

impl Module for CountryPoModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("country_po", "1.0.0", "Countries").depends(&["base"])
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
    <record id="base.lang_es_PE" model="res.lang">
        <field name="active">True</field>
    </record>
    <record id="pe" model="test.country">
        <field name="name">Peru</field>
        <field name="code">PE</field>
    </record>
    <record id="view_country_form" model="ir.ui.view">
        <field name="name">test.country.form</field>
        <field name="model">test.country</field>
        <field name="arch" type="xml">
            <form string="Country">
                <group string="Identity"><field name="name" placeholder="Name"/></group>
                <div>Fill <b>both</b> fields</div>
            </form>
        </field>
    </record>
    <data noupdate="1">
        <record id="cl" model="test.country">
            <field name="name">Chile</field>
            <field name="code">CL</field>
        </record>
    </data>
</crisol>"#,
        )]
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        vec![
            ModuleTranslationFile::new(
                "i18n/es.po",
                &Self::po(
                    "es",
                    &[
                        ("model:test.country,name:country_po.pe", "Peru", "Perú"),
                        (
                            "model:test.country,name:country_po.cl",
                            "Chile",
                            "Chile (es)",
                        ),
                        (
                            "model:test.country,name:country_po.unknown",
                            "Nowhere",
                            "Ninguna parte",
                        ),
                        (Self::FORM_TERMS, "Country", "País"),
                        (Self::FORM_TERMS, "Identity", "Identidad"),
                        (
                            Self::FORM_TERMS,
                            "Fill <b>both</b> fields",
                            "Complete <b>ambos</b> campos",
                        ),
                        (Self::FORM_TERMS, "Name", "Nombre"),
                    ],
                ),
            ),
            ModuleTranslationFile::new(
                "i18n/es_419.po",
                &Self::po(
                    "es_419",
                    &[(
                        "model:test.country,name:country_po.pe",
                        "Peru",
                        "Perú (latino)",
                    )],
                ),
            ),
            ModuleTranslationFile::new(
                "i18n_extra/es_PE.po",
                &Self::po(
                    "es_PE",
                    &[
                        (
                            "model:test.country,name:country_po.cl",
                            "Chile",
                            "Chile (Perú)",
                        ),
                        (Self::FORM_TERMS, "Name", "Denominación"),
                    ],
                ),
            ),
        ]
    }
}

async fn record_id(environment: &mut Environment, xml_id: &str) -> i64 {
    let identifier = ExternalIdentifier::parse(xml_id, "").unwrap();
    ExternalIdentifierStore::record_id(environment, &identifier)
        .await
        .unwrap()
}

async fn name(environment: &mut Environment, id: i64, language: &str) -> Value {
    environment.context_mut().set_language(language);
    let rows = environment
        .browse("test.country", vec![id])
        .read(environment, &["name"])
        .await
        .unwrap();
    environment.context_mut().set_language("en_US");
    rows[0].get("name").cloned().unwrap()
}

#[tokio::test]
async fn module_terms_follow_the_chain_noupdate_and_language_activation() {
    let database = DisposableDatabase::create("loader_translation_import").await;
    let pool = database.pool.clone();
    let modules: Vec<&dyn Module> = vec![&BaseModule, &CountryPoModule];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["country_po".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
    ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    let peru = record_id(&mut environment, "country_po.pe").await;
    let chile = record_id(&mut environment, "country_po.cl").await;
    assert_eq!(
        name(&mut environment, peru, "es_PE").await,
        Value::from("Perú (latino)")
    );
    assert_eq!(
        name(&mut environment, chile, "es_PE").await,
        Value::from("Chile (Perú)")
    );
    environment.commit().await.unwrap();
    let stored: serde_json::Value = sqlx::query("SELECT name FROM test_country WHERE id = $1")
        .bind(peru)
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(
        stored,
        serde_json::json!({"en_US": "Peru", "es_PE": "Perú (latino)"}),
        "translations are stored under the full code of active languages only"
    );

    let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
    environment.context_mut().set_language("es_PE");
    for (id, text) in [(peru, "Mi Perú"), (chile, "Mi Chile")] {
        environment
            .browse("test.country", vec![id])
            .write(&mut environment, FieldValues::new().with("name", text))
            .await
            .unwrap();
    }
    environment.context_mut().set_language("en_US");
    ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    assert_eq!(
        name(&mut environment, peru, "es_PE").await,
        Value::from("Perú (latino)"),
        "updates overwrite translations of updatable records"
    );
    assert_eq!(
        name(&mut environment, chile, "es_PE").await,
        Value::from("Mi Chile"),
        "noupdate records keep their translations"
    );
    environment.context_mut().set_language("es_PE");
    let form = XmlDocumentWriter::write(
        &ViewArchService::resolve(&mut environment, "country_po.view_country_form")
            .await
            .unwrap(),
    );
    assert_eq!(
        form,
        r#"<form string="País"><group string="Identidad"><field name="name" placeholder="Denominación"/></group><div>Complete <b>ambos</b> campos</div></form>"#
    );
    environment.context_mut().set_language("en_US");
    let form = XmlDocumentWriter::write(
        &ViewArchService::resolve(&mut environment, "country_po.view_country_form")
            .await
            .unwrap(),
    );
    assert!(form.starts_with(r#"<form string="Country">"#), "{form}");

    let catalog = TranslationCatalog::from_modules(&modules).unwrap();
    LanguageInstaller::install(
        &mut environment,
        &catalog,
        &["es_MX".to_owned()],
        TranslationOverwrite::UpdatableRecords,
    )
    .await
    .unwrap();
    assert!(
        LanguageInstaller::active_codes(&mut environment)
            .await
            .unwrap()
            .contains(&"es_MX".to_owned())
    );
    assert_eq!(
        name(&mut environment, peru, "es_MX").await,
        Value::from("Perú (latino)")
    );
    assert_eq!(
        name(&mut environment, chile, "es_MX").await,
        Value::from("Chile (es)")
    );

    LanguageInstaller::install(
        &mut environment,
        &catalog,
        &["es_PE".to_owned()],
        TranslationOverwrite::Everything,
    )
    .await
    .unwrap();
    assert_eq!(
        name(&mut environment, chile, "es_PE").await,
        Value::from("Chile (Perú)"),
        "a forced overwrite reaches noupdate records"
    );
    let error = LanguageInstaller::install(
        &mut environment,
        &catalog,
        &["xx_XX".to_owned()],
        TranslationOverwrite::UpdatableRecords,
    )
    .await
    .unwrap_err();
    assert!(error.to_string().contains("xx_XX"), "{error}");
}

async fn state_name(environment: &mut Environment, xml_id: &str, language: &str) -> Value {
    let id = record_id(environment, xml_id).await;
    environment.context_mut().set_language(language);
    let rows = environment
        .browse("res.country.state", vec![id])
        .read(environment, &["name"])
        .await
        .unwrap();
    environment.context_mut().set_language("en_US");
    rows[0].get("name").cloned().unwrap()
}

#[tokio::test]
async fn peru_turns_on_spanish_with_its_own_department_names() {
    let database = DisposableDatabase::create("loader_l10n_pe_translations").await;
    let pool = database.pool.clone();
    let modules: Vec<&dyn Module> = vec![&BaseModule, &L10nPeModule];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["l10n_pe".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
    ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    assert!(
        LanguageInstaller::active_codes(&mut environment)
            .await
            .unwrap()
            .contains(&"es_PE".to_owned())
    );
    assert_eq!(
        state_name(&mut environment, "base.state_pe_12", "es_PE").await,
        Value::from("Junín"),
        "l10n_pe's es_PE.po overrides base's es.po"
    );
    assert_eq!(
        state_name(&mut environment, "base.state_pe_12", "en_US").await,
        Value::from("Junin")
    );
    let catalog = TranslationCatalog::from_modules(&modules).unwrap();
    LanguageInstaller::install(
        &mut environment,
        &catalog,
        &["es_MX".to_owned()],
        TranslationOverwrite::UpdatableRecords,
    )
    .await
    .unwrap();
    assert_eq!(
        state_name(&mut environment, "base.state_pe_12", "es_MX").await,
        Value::from("Departamento de Junín"),
        "other Spanish languages keep base's names"
    );
    let ubigeo = record_id(
        &mut environment,
        "l10n_pe.field_res_country_state__l10n_pe_ubigeo",
    )
    .await;
    environment.context_mut().set_language("es_PE");
    let help = environment
        .browse("ir.model.fields", vec![ubigeo])
        .read(&mut environment, &["help"])
        .await
        .unwrap();
    assert_eq!(
        help[0].get("help"),
        Some(&Value::from(
            "Código ubigeo INEI del departamento, por ejemplo 15 para Lima"
        ))
    );
}

#[tokio::test]
async fn environments_translate_module_messages_with_the_catalog() {
    let database =
        crisol_testkit::TestDatabase::with_modules("loader_message_translator", &[&BaseModule])
            .await;
    let modules: Vec<&dyn Module> = vec![&BaseModule];
    let catalog = std::sync::Arc::new(TranslationCatalog::from_modules(&modules).unwrap());
    let term = crisol_module_base::models::WindowAction::RESERVED_NEW;
    let environment = database.environment().await;
    assert_eq!(
        environment.translate(&term),
        term.source,
        "English without a catalog"
    );
    let environment = environment
        .with_services(|services| services.with_translator(catalog))
        .with_context(|context| context.with_language("es_PE"));
    let spanish = environment.translate(&term);
    assert_ne!(spanish, term.source);
    assert!(spanish.contains("reservad"), "{spanish}");
}
