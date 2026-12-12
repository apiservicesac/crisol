use crate::support::TestDatabase;
use crisol_core::{FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Order};
use crisol_orm::{Module, RegistryBuilder};

struct CatalogModule;

impl Module for CatalogModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("catalog", "1.0.0", "Catalog")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry
            .model(ModelDefinition::new("catalog.tag", "Tag").field(FieldDefinition::char("name")));
        registry.model(
            ModelDefinition::new("catalog.account", "Account")
                .rec_name("code")
                .order(Order::by("code"))
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::char("code").required())
                .field(FieldDefinition::boolean("active").default(true)),
        );
        registry.model(
            ModelDefinition::new("catalog.move", "Journal entry")
                .field(FieldDefinition::integer("number")),
        );
    }
}

#[tokio::test]
async fn rec_name_defaults_to_name_and_can_be_chosen() {
    let database =
        TestDatabase::synchronized("orm2_rec_name", &[&CatalogModule], &["catalog"]).await;
    let registry = &database.registry;
    assert_eq!(
        registry.model("catalog.tag").unwrap().rec_name.as_deref(),
        Some("name")
    );
    assert_eq!(
        registry
            .model("catalog.account")
            .unwrap()
            .rec_name
            .as_deref(),
        Some("code")
    );
    assert_eq!(registry.model("catalog.move").unwrap().rec_name, None);

    let mut environment = database.environment().await;
    let accounts = environment
        .create(
            "catalog.account",
            vec![
                FieldValues::new().with("name", "Cash").with("code", "1011"),
                FieldValues::new().with("name", "Bank").with("code", "1041"),
                FieldValues::new()
                    .with("name", "Old")
                    .with("code", "1099")
                    .with("active", false),
            ],
        )
        .await
        .unwrap();
    let moves = environment
        .create("catalog.move", vec![FieldValues::new().with("number", 7)])
        .await
        .unwrap();

    let names = environment
        .display_names("catalog.account", accounts.ids())
        .await
        .unwrap();
    assert_eq!(names[&accounts.ids()[0]], "1011");
    assert_eq!(
        names[&accounts.ids()[2]],
        "1099",
        "archived records keep their name"
    );
    let move_id = moves.ids()[0];
    let names = environment
        .display_names("catalog.move", &[move_id])
        .await
        .unwrap();
    assert_eq!(names[&move_id], format!("Journal entry #{move_id}"));

    let found = environment
        .name_search("catalog.account", " 104 ", 8)
        .await
        .unwrap();
    assert_eq!(found, vec![(accounts.ids()[1], "1041".to_owned())]);
    let all = environment
        .name_search("catalog.account", "", 8)
        .await
        .unwrap();
    assert_eq!(all.len(), 2, "blank queries list active records");
}

#[tokio::test]
async fn unknown_rec_name_is_rejected() {
    struct BrokenModule;
    impl Module for BrokenModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new("broken", "1.0.0", "Broken")
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(ModelDefinition::new("broken.item", "Broken").rec_name("title"));
        }
    }
    let error = RegistryBuilder::build(&[&BrokenModule], &["broken".to_owned()])
        .err()
        .unwrap();
    assert!(error.to_string().contains("title"));
}
