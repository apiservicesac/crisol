use crate::support::TestDatabase;
use crisol_core::{
    DomainParser, FieldDefinition, FieldValues, GroupBy, ModelDefinition, ModuleManifest, Order,
    Value,
};
use crisol_orm::sql::TranslatedText;
use crisol_orm::{Environment, Module, RegistryBuilder, SearchOptions};
use serde_json::json;

struct CountryModule;

impl Module for CountryModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("country", "1.0.0", "Countries")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("test.country", "Country")
                .order(Order::by("name"))
                .field(FieldDefinition::char("name").translate().required())
                .field(FieldDefinition::char("code"))
                .field(FieldDefinition::html("note").translate()),
        );
    }
}

async fn names(environment: &mut Environment, domain: serde_json::Value) -> Vec<String> {
    let domain = DomainParser::parse(&domain).unwrap();
    environment
        .search_read("test.country", &domain, &["name"], &SearchOptions::new())
        .await
        .unwrap()
        .iter()
        .map(|row| row.get("name").unwrap().as_text().unwrap().to_owned())
        .collect()
}

async fn arch(environment: &mut Environment, view: &crisol_orm::RecordSet) -> Option<Value> {
    view.read(environment, &["arch_db"]).await.unwrap()[0]
        .get("arch_db")
        .cloned()
}

#[test]
fn the_fallback_chain_goes_to_the_regional_and_base_languages_then_english() {
    assert_eq!(
        TranslatedText::fallback_chain("es_PE"),
        ["es_PE", "es_419", "es", "en_US"]
    );
    assert_eq!(TranslatedText::fallback_chain("en_US"), ["en_US", "en"]);
    assert_eq!(TranslatedText::fallback_chain("fr"), ["fr", "en_US"]);
    assert_eq!(
        TranslatedText::pick(Some(json!({"es": "Alemania", "en_US": "Germany"})), "es_PE"),
        Value::from("Alemania")
    );
    assert_eq!(
        TranslatedText::pick(Some(json!({"de_DE": "Deutschland"})), "es_PE"),
        Value::from("Deutschland"),
        "the first stored value is the last resort"
    );
}

#[test]
fn stored_values_of_peruvian_spanish_fall_back_to_latin_american_spanish() {
    assert_eq!(
        TranslatedText::pick(
            Some(json!({"es_419": "Bandeja de entrada", "en_US": "Inbox"})),
            "es_PE"
        ),
        Value::from("Bandeja de entrada")
    );
}

#[tokio::test]
async fn translatable_fields_read_write_search_and_order_by_language() {
    let database =
        TestDatabase::synchronized("orm2_translations", &[&CountryModule], &["country"]).await;
    let mut environment = database.environment().await;
    let countries = environment
        .create(
            "test.country",
            vec![
                FieldValues::new()
                    .with("name", "Germany")
                    .with("code", "DE"),
                FieldValues::new().with("name", "Peru").with("code", "PE"),
                FieldValues::new().with("name", "Spain").with("code", "ES"),
            ],
        )
        .await
        .unwrap();
    let ids = countries.ids().to_vec();
    environment.commit().await.unwrap();

    let mut spanish = database
        .environment()
        .await
        .with_context(|context| context.with_language("es_PE"));
    spanish
        .browse("test.country", vec![ids[0]])
        .write(&mut spanish, FieldValues::new().with("name", "Alemania"))
        .await
        .unwrap();
    spanish.context_mut().set_language("es");
    spanish
        .browse("test.country", vec![ids[1]])
        .write(&mut spanish, FieldValues::new().with("name", "Perú"))
        .await
        .unwrap();
    spanish.context_mut().set_language("es_PE");
    spanish
        .browse("test.country", vec![ids[2]])
        .write(
            &mut spanish,
            FieldValues::new()
                .with("name", "España")
                .with("note", "<b>Hola</b><script>x</script>"),
        )
        .await
        .unwrap();

    assert_eq!(
        names(&mut spanish, json!([])).await,
        ["Alemania", "España", "Perú"],
        "ordered by the Spanish names, Perú read through `es`"
    );
    assert_eq!(
        names(&mut spanish, json!([["name", "ilike", "alem"]])).await,
        ["Alemania"]
    );
    assert_eq!(
        names(&mut spanish, json!([["name", "=", "Perú"]])).await,
        ["Perú"]
    );
    assert!(
        names(&mut spanish, json!([["name", "=", "Germany"]]))
            .await
            .is_empty()
    );
    let note = &spanish
        .browse("test.country", vec![ids[2]])
        .read(&mut spanish, &["note"])
        .await
        .unwrap()[0];
    assert_eq!(note.get("note"), Some(&Value::from("<b>Hola</b>")));
    spanish.commit().await.unwrap();

    let mut english = database.environment().await;
    assert_eq!(
        names(&mut english, json!([])).await,
        ["Germany", "Peru", "Spain"],
        "English values are untouched"
    );
    assert_eq!(
        names(&mut english, json!([["name", "ilike", "alem"]]))
            .await
            .len(),
        0
    );
    let groups = english
        .read_group(
            "test.country",
            &crisol_core::Domain::all(),
            &GroupBy::field("name"),
            &[],
        )
        .await
        .unwrap();
    assert_eq!(groups[0].value, Value::from("Germany"));

    let mut french = database
        .environment()
        .await
        .with_context(|context| context.with_language("fr_FR"));
    assert_eq!(
        names(&mut french, json!([])).await,
        ["Germany", "Peru", "Spain"],
        "missing languages fall back to English"
    );

    let mut created_in_spanish = database
        .environment()
        .await
        .with_context(|context| context.with_language("es_PE"));
    let chile = created_in_spanish
        .create(
            "test.country",
            vec![FieldValues::new().with("name", "Chile")],
        )
        .await
        .unwrap();
    created_in_spanish.commit().await.unwrap();
    let mut english = database.environment().await;
    let row = &chile.read(&mut english, &["name"]).await.unwrap()[0];
    assert_eq!(
        row.get("name"),
        Some(&Value::from("Chile")),
        "creating fills en_US"
    );
}

#[tokio::test]
async fn only_text_fields_can_be_translated() {
    struct BrokenModule;
    impl Module for BrokenModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new("broken", "1.0.0", "Broken")
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(
                ModelDefinition::new("broken.item", "Broken")
                    .field(FieldDefinition::integer("count").translate()),
            );
        }
    }
    let error = RegistryBuilder::build(&[&BrokenModule], &["broken".to_owned()])
        .err()
        .unwrap();
    assert!(error.to_string().contains("can be translated"));
}

#[tokio::test]
async fn term_translated_fields_drop_other_languages_when_the_source_changes() {
    struct ViewModule;
    impl Module for ViewModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new("views", "1.0.0", "Views")
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(
                ModelDefinition::new("test.view", "View")
                    .field(FieldDefinition::text("arch_db").translate_terms()),
            );
        }
    }
    let database =
        TestDatabase::synchronized("orm2_term_translations", &[&ViewModule], &["views"]).await;
    let mut environment = database.environment().await;
    let view = environment
        .create(
            "test.view",
            vec![FieldValues::new().with("arch_db", "<form string=\"Contact\"/>")],
        )
        .await
        .unwrap();
    environment.context_mut().set_language("es_PE");
    view.write(
        &mut environment,
        FieldValues::new().with("arch_db", "<form string=\"Contacto\"/>"),
    )
    .await
    .unwrap();
    assert_eq!(
        arch(&mut environment, &view).await,
        Some(Value::from("<form string=\"Contacto\"/>"))
    );
    environment.context_mut().set_language("en_US");
    view.write(
        &mut environment,
        FieldValues::new().with("arch_db", "<form string=\"Partner\"/>"),
    )
    .await
    .unwrap();
    environment.context_mut().set_language("es_PE");
    assert_eq!(
        arch(&mut environment, &view).await,
        Some(Value::from("<form string=\"Partner\"/>")),
        "a new source structure invalidates the old translations"
    );
}

#[tokio::test]
async fn a_field_that_becomes_translatable_keeps_its_text_as_english() {
    struct PlainModule;
    impl Module for PlainModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new("plain", "1.0.0", "Plain")
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(
                ModelDefinition::new("test.country", "Country")
                    .field(FieldDefinition::char("name").required()),
            );
        }
    }
    let database =
        TestDatabase::synchronized("orm2_translatable_column", &[&PlainModule], &["plain"]).await;
    let mut environment = database.environment().await;
    let peru = environment
        .create(
            "test.country",
            vec![FieldValues::new().with("name", "Peru")],
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();

    let registry = std::sync::Arc::new(
        RegistryBuilder::build(&[&CountryModule], &["country".to_owned()]).unwrap(),
    );
    let mut environment = Environment::begin(registry.clone(), &database.pool)
        .await
        .unwrap();
    let report = crisol_orm::SchemaSynchronizer::synchronize(&mut environment)
        .await
        .unwrap();
    assert_eq!(report.columns_translated, ["test_country.name"]);
    let again = crisol_orm::SchemaSynchronizer::synchronize(&mut environment)
        .await
        .unwrap();
    assert!(again.columns_translated.is_empty());
    environment.context_mut().set_language("es_PE");
    let row = &environment
        .browse("test.country", peru.ids().to_vec())
        .read(&mut environment, &["name"])
        .await
        .unwrap()[0];
    assert_eq!(row.get("name"), Some(&Value::from("Peru")));
}
