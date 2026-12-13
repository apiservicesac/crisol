use crate::support::TestDatabase;
use crisol_core::{
    DomainParser, FieldDefinition, FieldKind, FieldValues, ModelDefinition, ModuleManifest, Order,
    Value,
};
use crisol_orm::{Environment, Module, RegistryBuilder, SearchOptions};
use serde_json::json;

struct ContactsModule;

impl Module for ContactsModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("contacts", "1.0.0", "Contacts")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("test.country", "Country")
                .field(FieldDefinition::char("name").translate())
                .field(FieldDefinition::char("code")),
        );
        registry.model(
            ModelDefinition::new("test.partner", "Contact")
                .field(FieldDefinition::char("name").required())
                .field(FieldDefinition::selection(
                    "lang",
                    &[("en_US", "English"), ("es_PE", "Spanish (PE)")],
                ))
                .field(FieldDefinition::many2one("country_id", "test.country")),
        );
        registry.model(
            ModelDefinition::new("sale.order", "Order")
                .field(FieldDefinition::char("name").required())
                .field(FieldDefinition::many2one("partner_id", "test.partner"))
                .field(FieldDefinition::selection("partner_lang", &[]).related("partner_id.lang"))
                .field(
                    FieldDefinition::many2one("partner_country_id", "test.country")
                        .related("partner_id.country_id"),
                )
                .field(FieldDefinition::char("country_code").related("partner_id.country_id.code"))
                .field(FieldDefinition::char("country_name").related("partner_country_id.name")),
        );
    }
}

async fn seeded() -> (TestDatabase, Environment, Vec<i64>, Vec<i64>) {
    let database =
        TestDatabase::synchronized("orm2_related", &[&ContactsModule], &["contacts"]).await;
    let mut environment = database.environment().await;
    let countries = environment
        .create(
            "test.country",
            vec![
                FieldValues::new().with("name", "Peru").with("code", "PE"),
                FieldValues::new().with("name", "Chile").with("code", "CL"),
            ],
        )
        .await
        .unwrap();
    let partners = environment
        .create(
            "test.partner",
            vec![
                FieldValues::new()
                    .with("name", "Ana")
                    .with("lang", "es_PE")
                    .with("country_id", countries.ids()[0]),
                FieldValues::new()
                    .with("name", "Bob")
                    .with("lang", "en_US")
                    .with("country_id", countries.ids()[1]),
            ],
        )
        .await
        .unwrap();
    let orders = environment
        .create(
            "sale.order",
            vec![
                FieldValues::new()
                    .with("name", "SO1")
                    .with("partner_id", partners.ids()[0]),
                FieldValues::new()
                    .with("name", "SO2")
                    .with("partner_id", partners.ids()[1]),
                FieldValues::new().with("name", "SO3"),
            ],
        )
        .await
        .unwrap();
    (
        database,
        environment,
        orders.ids().to_vec(),
        partners.ids().to_vec(),
    )
}

#[tokio::test]
async fn registry_resolves_kinds_and_paths() {
    let (database, ..) = seeded().await;
    let order = database.registry.model("sale.order").unwrap();
    let lang = order.field("partner_lang").unwrap();
    assert!(matches!(&lang.kind, FieldKind::Selection(options) if options.len() == 2));
    assert!(!lang.has_column() && !lang.readonly);
    let name = order.field("country_name").unwrap();
    assert_eq!(
        name.related.as_ref().unwrap().path.as_str(),
        "partner_id.country_id.name",
        "hops through related fields are expanded"
    );
    assert!(name.translation.is_translated() && name.readonly);
}

#[tokio::test]
async fn related_fields_read_in_one_query_per_hop() {
    let (_database, mut environment, orders, _) = seeded().await;
    let before = environment.query_count();
    let rows = environment
        .browse("sale.order", orders.clone())
        .read(
            &mut environment,
            &[
                "partner_lang",
                "partner_country_id",
                "country_code",
                "country_name",
            ],
        )
        .await
        .unwrap();
    assert!(
        environment.query_count() - before <= 3,
        "orders, partners, countries"
    );
    assert_eq!(rows[0].get("partner_lang"), Some(&Value::from("es_PE")));
    assert_eq!(rows[0].get("country_code"), Some(&Value::from("PE")));
    assert_eq!(rows[1].get("country_name"), Some(&Value::from("Chile")));
    assert_eq!(rows[2].get("partner_lang"), Some(&Value::Null));
    assert!(
        rows[0].get("partner_id").is_none(),
        "the link is not returned unasked"
    );
    assert!(matches!(
        rows[0].get("partner_country_id"),
        Some(Value::Integer(_))
    ));
}

async fn order_names(
    environment: &mut Environment,
    domain: serde_json::Value,
    order: &str,
) -> Vec<String> {
    let domain = DomainParser::parse(&domain).unwrap();
    environment
        .search_read(
            "sale.order",
            &domain,
            &["name"],
            &SearchOptions::new().order(Order::parse(order).unwrap()),
        )
        .await
        .unwrap()
        .iter()
        .map(|row| row.get("name").unwrap().as_text().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn related_fields_search_and_order_through_the_link() {
    let (_database, mut environment, ..) = seeded().await;
    assert_eq!(
        order_names(
            &mut environment,
            json!([["partner_lang", "=", "es_PE"]]),
            "id"
        )
        .await,
        ["SO1"]
    );
    assert_eq!(
        order_names(
            &mut environment,
            json!([["country_code", "in", ["CL", "AR"]]]),
            "id"
        )
        .await,
        ["SO2"]
    );
    assert_eq!(
        order_names(
            &mut environment,
            json!([["partner_country_id.code", "=", "PE"]]),
            "id"
        )
        .await,
        ["SO1"]
    );
    assert_eq!(
        order_names(&mut environment, json!([]), "country_code, name").await,
        ["SO2", "SO1", "SO3"]
    );
    assert_eq!(
        order_names(
            &mut environment,
            json!([]),
            "partner_lang desc nulls last, country_name"
        )
        .await,
        ["SO1", "SO2", "SO3"]
    );
}

#[tokio::test]
async fn single_hop_related_fields_write_through() {
    let (_database, mut environment, orders, partners) = seeded().await;
    environment
        .browse("sale.order", vec![orders[1]])
        .write(
            &mut environment,
            FieldValues::new().with("partner_lang", "es_PE"),
        )
        .await
        .unwrap();
    let partner = &environment
        .browse("test.partner", vec![partners[1]])
        .read(&mut environment, &["lang"])
        .await
        .unwrap()[0];
    assert_eq!(partner.get("lang"), Some(&Value::from("es_PE")));

    let error = environment
        .browse("sale.order", vec![orders[1]])
        .write(
            &mut environment,
            FieldValues::new().with("country_code", "XX"),
        )
        .await
        .unwrap_err();
    assert!(error.to_string().contains("cannot be written"));

    environment
        .create(
            "sale.order",
            vec![
                FieldValues::new()
                    .with("name", "SO4")
                    .with("partner_id", partners[0])
                    .with("partner_lang", "en_US"),
            ],
        )
        .await
        .unwrap();
    let partner = &environment
        .browse("test.partner", vec![partners[0]])
        .read(&mut environment, &["lang"])
        .await
        .unwrap()[0];
    assert_eq!(partner.get("lang"), Some(&Value::from("en_US")));
}

#[tokio::test]
async fn mismatched_related_kinds_are_rejected() {
    struct BrokenModule;
    impl Module for BrokenModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new("broken", "1.0.0", "Broken").depends(&["contacts"])
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.extend(
                crisol_core::ModelExtension::new("sale.order")
                    .field(FieldDefinition::integer("partner_name").related("partner_id.name")),
            );
        }
    }
    let error = RegistryBuilder::build(&[&ContactsModule, &BrokenModule], &["broken".to_owned()])
        .err()
        .unwrap();
    assert!(error.to_string().contains("declared as integer"), "{error}");
}

#[tokio::test]
async fn forms_read_related_fields_through_their_link() {
    let (_database, mut environment, _orders, partners) = seeded().await;
    let opened = environment
        .onchange(
            "sale.order",
            FieldValues::new().with("partner_id", partners[0]),
            None,
        )
        .await
        .unwrap();
    assert_eq!(opened.get("partner_lang"), Some(&Value::from("es_PE")));
    assert_eq!(opened.get("country_code"), Some(&Value::from("PE")));
    let changed = environment
        .onchange(
            "sale.order",
            FieldValues::new()
                .with("partner_id", partners[1])
                .with("partner_lang", "es_PE")
                .with("country_code", "PE"),
            Some("partner_id"),
        )
        .await
        .unwrap();
    assert_eq!(changed.get("partner_lang"), Some(&Value::from("en_US")));
    assert_eq!(changed.get("country_code"), Some(&Value::from("CL")));
}
