use crate::support::TestDatabase;
use crisol_core::{
    DomainParser, FieldDefinition, FieldIndex, FieldKind, FieldValues, ModelDefinition,
    ModelExtension, ModuleManifest, OnDelete, Order, Value,
};
use crisol_orm::{Environment, Module, RegistryBuilder, SearchOptions};
use serde_json::json;

struct TestBaseModule;

impl Module for TestBaseModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("test_base", "1.0.0", "Test base")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("test.country", "Country").field(FieldDefinition::char("code")),
        );
        registry.model(
            ModelDefinition::new("test.partner", "Contact")
                .field(FieldDefinition::char("name").required())
                .field(FieldDefinition::char("email"))
                .field(FieldDefinition::boolean("active").default(true))
                .field(FieldDefinition::many2one("country_id", "test.country"))
                .field(FieldDefinition::many2one("parent_id", "test.partner"))
                .field(FieldDefinition::one2many(
                    "child_ids",
                    "test.partner",
                    "parent_id",
                )),
        );
        registry.model(
            ModelDefinition::new("test.user", "User")
                .inherits("test.partner", "partner_id")
                .order(Order::by("name"))
                .field(FieldDefinition::char("login").required())
                .field(FieldDefinition::boolean("active").default(true)),
        );
        registry.model(
            ModelDefinition::new("test.user.badge", "Badge")
                .inherits("test.user", "user_id")
                .field(FieldDefinition::char("level")),
        );
    }
}

struct LocalizationModule;

impl Module for LocalizationModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("test_localization", "1.0.0", "Localization").depends(&["test_base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(
            ModelExtension::new("test.partner").field(FieldDefinition::char("district_code")),
        );
    }
}

async fn database(name: &str) -> TestDatabase {
    TestDatabase::synchronized(
        name,
        &[&TestBaseModule, &LocalizationModule],
        &["test_localization"],
    )
    .await
}

async fn user_logins(environment: &mut Environment, domain: serde_json::Value) -> Vec<String> {
    let domain = DomainParser::parse(&domain).unwrap();
    environment
        .search_read("test.user", &domain, &["login"], &SearchOptions::new())
        .await
        .unwrap()
        .iter()
        .map(|row| row.get("login").unwrap().as_text().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn the_registry_exposes_delegated_fields() {
    let database = database("orm2_delegation_registry").await;
    let users = database.registry.model("test.user").unwrap();
    let link = users.field("partner_id").unwrap();
    assert!(link.required && link.has_column());
    assert_eq!(link.index, FieldIndex::Btree);
    assert!(matches!(
        link.kind,
        FieldKind::Many2one {
            on_delete: OnDelete::Cascade,
            ..
        }
    ));
    let name = users.field("name").unwrap();
    assert!(name.is_delegated() && !name.has_column() && name.required);
    assert!(users.field("district_code").unwrap().is_delegated());
    assert!(
        !users.field("active").unwrap().is_delegated(),
        "own fields win"
    );
    let delegated: Vec<&str> = users
        .fields()
        .iter()
        .filter(|field| field.is_delegated())
        .map(|field| field.name.as_str())
        .collect();
    assert_eq!(
        delegated,
        [
            "name",
            "email",
            "country_id",
            "parent_id",
            "child_ids",
            "district_code"
        ]
    );
    assert_eq!(users.rec_name(), Some("name"));
    let badge = database.registry.model("test.user.badge").unwrap();
    assert_eq!(
        badge
            .field("email")
            .unwrap()
            .related
            .as_ref()
            .unwrap()
            .path
            .as_str(),
        "user_id.partner_id.email",
        "chains are followed"
    );
}

#[tokio::test]
async fn create_and_read_through_the_parent_within_budget() {
    let database = database("orm2_delegation_budget").await;
    let mut environment = database.environment().await;
    let rows: Vec<FieldValues> = (0..1000)
        .map(|position| {
            FieldValues::new()
                .with("name", format!("User {position:04}"))
                .with("email", format!("user{position}@crisol.dev"))
                .with("district_code", "150101")
                .with("login", format!("user{position}"))
        })
        .collect();
    let before = environment.query_count();
    let users = environment.create("test.user", rows).await.unwrap();
    assert!(
        environment.query_count() - before <= 2,
        "one INSERT for the partners, one for the users"
    );
    let partners = environment
        .search_count(
            "test.partner",
            &crisol_core::Domain::all(),
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(partners, 1000);

    let before = environment.query_count();
    let rows = users
        .read(
            &mut environment,
            &["login", "name", "email", "district_code"],
        )
        .await
        .unwrap();
    assert!(
        environment.query_count() - before <= 2,
        "users, then partners"
    );
    assert_eq!(rows[7].get("name"), Some(&Value::from("User 0007")));
    assert_eq!(rows[7].get("email"), Some(&Value::from("user7@crisol.dev")));
    assert_eq!(rows[7].get("district_code"), Some(&Value::from("150101")));

    let error = environment
        .create(
            "test.user",
            vec![FieldValues::new().with("login", "nameless")],
        )
        .await
        .unwrap_err();
    assert!(error.to_string().contains("test.partner.name"), "{error}");
}

#[tokio::test]
async fn write_search_order_and_unlink_through_the_link() {
    let database = database("orm2_delegation_crud").await;
    let mut environment = database.environment().await;
    let peru = environment
        .create("test.country", vec![FieldValues::new().with("code", "PE")])
        .await
        .unwrap()
        .ids()[0];
    let users = environment
        .create(
            "test.user",
            vec![
                FieldValues::new()
                    .with("name", "Zoe")
                    .with("login", "zoe")
                    .with("country_id", peru),
                FieldValues::new()
                    .with("name", "Adam")
                    .with("login", "adam"),
            ],
        )
        .await
        .unwrap();
    let ids = users.ids().to_vec();

    environment
        .browse("test.user", vec![ids[1]])
        .write(
            &mut environment,
            FieldValues::new()
                .with("name", "Adam Smith")
                .with("login", "asmith")
                .with("country_id", peru),
        )
        .await
        .unwrap();
    let row = &environment
        .browse("test.user", vec![ids[1]])
        .read(&mut environment, &["name", "login", "partner_id"])
        .await
        .unwrap()[0];
    assert_eq!(row.get("name"), Some(&Value::from("Adam Smith")));
    assert_eq!(row.get("login"), Some(&Value::from("asmith")));
    let partner_id = row.get("partner_id").and_then(Value::as_integer).unwrap();

    assert_eq!(
        user_logins(&mut environment, json!([])).await,
        ["asmith", "zoe"],
        "ordered by name"
    );
    assert_eq!(
        user_logins(&mut environment, json!([["name", "ilike", "smith"]])).await,
        ["asmith"]
    );
    assert_eq!(
        user_logins(&mut environment, json!([["country_id.code", "=", "PE"]])).await,
        ["asmith", "zoe"]
    );
    assert_eq!(
        environment.name_search("test.user", "zo", 5).await.unwrap(),
        vec![(ids[0], "Zoe".to_owned())]
    );

    environment
        .browse("test.user", vec![ids[1]])
        .unlink(&mut environment)
        .await
        .unwrap();
    let partner = environment
        .browse("test.partner", vec![partner_id])
        .read(&mut environment, &["name"])
        .await
        .unwrap();
    assert_eq!(
        partner[0].get("name"),
        Some(&Value::from("Adam Smith")),
        "the parent stays"
    );

    let zoe_partner = environment
        .browse("test.user", vec![ids[0]])
        .read(&mut environment, &["partner_id"])
        .await
        .unwrap()[0]
        .get("partner_id")
        .and_then(Value::as_integer)
        .unwrap();
    environment
        .browse("test.partner", vec![zoe_partner])
        .unlink(&mut environment)
        .await
        .unwrap();
    assert!(
        user_logins(&mut environment, json!([])).await.is_empty(),
        "the link cascades"
    );
}

#[tokio::test]
async fn an_existing_parent_can_be_linked_and_chains_create_every_level() {
    let database = database("orm2_delegation_chain").await;
    let mut environment = database.environment().await;
    let partner = environment
        .create(
            "test.partner",
            vec![FieldValues::new().with("name", "Existing")],
        )
        .await
        .unwrap()
        .ids()[0];
    let user = environment
        .create(
            "test.user",
            vec![
                FieldValues::new()
                    .with("partner_id", partner)
                    .with("email", "existing@crisol.dev")
                    .with("login", "existing"),
            ],
        )
        .await
        .unwrap();
    let row = &user
        .read(&mut environment, &["name", "email"])
        .await
        .unwrap()[0];
    assert_eq!(row.get("name"), Some(&Value::from("Existing")));
    assert_eq!(row.get("email"), Some(&Value::from("existing@crisol.dev")));

    let badges = environment
        .create(
            "test.user.badge",
            vec![
                FieldValues::new()
                    .with("name", "Gold")
                    .with("login", "gold")
                    .with("level", "3"),
            ],
        )
        .await
        .unwrap();
    let row = &badges
        .read(&mut environment, &["name", "login", "level"])
        .await
        .unwrap()[0];
    assert_eq!(row.get("name"), Some(&Value::from("Gold")));
    assert_eq!(row.get("login"), Some(&Value::from("gold")));
    badges
        .write(
            &mut environment,
            FieldValues::new().with("name", "Platinum"),
        )
        .await
        .unwrap();
    let domain = DomainParser::parse(&json!([["name", "=", "Platinum"]])).unwrap();
    assert_eq!(
        environment
            .search_count("test.partner", &domain, &SearchOptions::new())
            .await
            .unwrap(),
        1
    );
}

#[test]
fn delegated_fields_belong_to_the_modules_of_the_parent_field() {
    let registry = RegistryBuilder::build(
        &[&TestBaseModule, &LocalizationModule],
        &["test_localization".to_owned()],
    )
    .unwrap();
    let users = registry.model("test.user").unwrap();
    assert_eq!(users.field_modules("login"), ["test_base"]);
    assert_eq!(users.field_modules("email"), ["test_base"]);
    assert_eq!(users.field_modules("district_code"), ["test_localization"]);
    let badge = registry.model("test.user.badge").unwrap();
    assert_eq!(badge.field_modules("district_code"), ["test_localization"]);
    let partner = registry.model("test.partner").unwrap();
    assert_eq!(
        partner.field_modules("district_code"),
        ["test_localization"]
    );
}
