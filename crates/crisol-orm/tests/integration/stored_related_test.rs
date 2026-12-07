use std::sync::Arc;

use crate::support::TestDatabase;
use crisol_core::{
    CrisolError, DomainParser, FieldComputer, FieldDefinition, FieldValues, ModelDefinition,
    ModuleManifest, Value,
};
use crisol_orm::{Environment, Module, RegistryBuilder, SearchOptions};
use serde_json::json;

/// `ES_PE` from `es_PE`: depends on a stored related field.
struct UpperLanguage;

impl FieldComputer for UpperLanguage {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(record
            .get("partner_lang")
            .and_then(Value::as_text)
            .map_or(Value::Null, |lang| Value::from(lang.to_uppercase())))
    }
}

struct StoredModule;

impl Module for StoredModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("stored", "1.0.0", "Stored related")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("res.country", "Country").field(FieldDefinition::char("code")),
        );
        registry.model(
            ModelDefinition::new("res.partner", "Contact")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::char("lang"))
                .field(FieldDefinition::many2one("country_id", "res.country")),
        );
        registry.model(
            ModelDefinition::new("sale.order", "Order")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::many2one("partner_id", "res.partner"))
                .field(
                    FieldDefinition::char("partner_lang")
                        .related("partner_id.lang")
                        .store(),
                )
                .field(
                    FieldDefinition::char("country_code")
                        .related("partner_id.country_id.code")
                        .store(),
                )
                .field(
                    FieldDefinition::char("lang_label")
                        .computed(&["partner_lang"], Arc::new(UpperLanguage))
                        .store(),
                ),
        );
    }
}

async fn stored(environment: &mut Environment, ids: &[i64]) -> Vec<(Value, Value, Value)> {
    environment
        .browse("sale.order", ids.to_vec())
        .read(environment, &["partner_lang", "country_code", "lang_label"])
        .await
        .unwrap()
        .into_iter()
        .map(|row| {
            (
                row.get("partner_lang").cloned().unwrap(),
                row.get("country_code").cloned().unwrap(),
                row.get("lang_label").cloned().unwrap(),
            )
        })
        .collect()
}

#[tokio::test]
async fn stored_related_fields_follow_their_sources() {
    let database =
        TestDatabase::synchronized("orm2_stored_related", &[&StoredModule], &["stored"]).await;
    let schema = database.registry.model("sale.order").unwrap();
    assert!(schema.field("partner_lang").unwrap().has_column());
    assert_eq!(database.registry.related_triggers("res.country").len(), 1);

    let mut environment = database.environment().await;
    let peru = environment
        .create("res.country", vec![FieldValues::new().with("code", "PE")])
        .await
        .unwrap()
        .ids()[0];
    let partners = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Ana")
                    .with("lang", "es_PE")
                    .with("country_id", peru),
                FieldValues::new().with("name", "Bob").with("lang", "en_US"),
            ],
        )
        .await
        .unwrap();
    let rows: Vec<FieldValues> = (0..1000)
        .map(|position| {
            FieldValues::new()
                .with("name", format!("SO{position}"))
                .with("partner_id", partners.ids()[position % 2])
        })
        .collect();
    let before = environment.query_count();
    let orders = environment.create("sale.order", rows).await.unwrap();
    assert_eq!(
        environment.query_count() - before,
        4,
        "the stored related values are read before one INSERT that writes them with the \
         field computed from them; nothing is updated afterwards"
    );
    let ids = orders.ids().to_vec();
    assert_eq!(
        stored(&mut environment, &ids[..2]).await,
        [
            (
                Value::from("es_PE"),
                Value::from("PE"),
                Value::from("ES_PE")
            ),
            (Value::from("en_US"), Value::Null, Value::from("EN_US")),
        ],
        "fields computed from stored related ones are right after the create"
    );

    let before = environment.query_count();
    environment
        .browse("res.partner", vec![partners.ids()[0]])
        .write(&mut environment, FieldValues::new().with("lang", "es_AR"))
        .await
        .unwrap();
    assert_eq!(
        environment.query_count() - before,
        4,
        "UPDATE partner, refresh 500 orders, read and recompute their label"
    );
    assert_eq!(
        stored(&mut environment, &ids[..1]).await,
        [(
            Value::from("es_AR"),
            Value::from("PE"),
            Value::from("ES_AR")
        )]
    );

    environment
        .browse("res.country", vec![peru])
        .write(&mut environment, FieldValues::new().with("code", "PER"))
        .await
        .unwrap();
    environment
        .browse("sale.order", vec![ids[1]])
        .write(
            &mut environment,
            FieldValues::new().with("partner_id", partners.ids()[0]),
        )
        .await
        .unwrap();
    assert_eq!(
        stored(&mut environment, &ids[..2]).await,
        [
            (
                Value::from("es_AR"),
                Value::from("PER"),
                Value::from("ES_AR")
            ),
            (
                Value::from("es_AR"),
                Value::from("PER"),
                Value::from("ES_AR")
            ),
        ]
    );

    environment
        .browse("sale.order", vec![ids[2]])
        .write(
            &mut environment,
            FieldValues::new().with("partner_lang", "pt_BR"),
        )
        .await
        .unwrap();
    let partner = &environment
        .browse("res.partner", vec![partners.ids()[0]])
        .read(&mut environment, &["lang"])
        .await
        .unwrap()[0];
    assert_eq!(
        partner.get("lang"),
        Some(&Value::from("pt_BR")),
        "single hops write through"
    );

    let domain = DomainParser::parse(&json!([["country_code", "=", "PER"]])).unwrap();
    let count = environment
        .search_count("sale.order", &domain)
        .await
        .unwrap();
    assert_eq!(count, 501);
    let found = environment
        .search(
            "sale.order",
            &domain,
            &SearchOptions::new().order("partner_lang, id").limit(1),
        )
        .await
        .unwrap();
    assert_eq!(found.ids(), &ids[..1]);
}
