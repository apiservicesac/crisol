mod support;

use std::sync::Arc;

use crisol_core::{
    DomainParser, FieldDefinition, FieldIndex, FieldValues, ModelDefinition, ModuleManifest, Value,
};
use crisol_orm::{Environment, Module, RegistryBuilder, SchemaSynchronizer, SearchOptions};
use serde_json::json;
use support::TestDatabase;

struct CatalogModule {
    parent_store: bool,
}

impl Module for CatalogModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("catalog", "1.0.0", "Catalog")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        let mut category = ModelDefinition::new("product.category", "Category")
            .field(FieldDefinition::char("name"))
            .field(FieldDefinition::many2one("parent_id", "product.category"));
        if self.parent_store {
            category = category.parent_store();
        }
        registry.model(category);
        registry.model(
            ModelDefinition::new("product.item", "Product")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::many2one("categ_id", "product.category")),
        );
    }
}

const HIERARCHICAL: CatalogModule = CatalogModule { parent_store: true };

async fn create(environment: &mut Environment, name: &str, parent: Option<i64>) -> i64 {
    let mut values = FieldValues::new().with("name", name);
    if let Some(parent) = parent {
        values.insert("parent_id", Value::Integer(parent));
    }
    environment
        .create("product.category", vec![values])
        .await
        .unwrap()
        .ids()[0]
}

async fn path(environment: &mut Environment, id: i64) -> String {
    environment
        .browse("product.category", vec![id])
        .read(environment, &["parent_path"])
        .await
        .unwrap()[0]
        .get("parent_path")
        .and_then(Value::as_text)
        .unwrap_or_default()
        .to_owned()
}

async fn search(environment: &mut Environment, model: &str, domain: serde_json::Value) -> Vec<i64> {
    let domain = DomainParser::parse(&domain).unwrap();
    environment
        .search(model, &domain, &SearchOptions::new())
        .await
        .unwrap()
        .ids()
        .to_vec()
}

#[test]
fn domains_serialize_back_to_prefix_notation() {
    let source = json!([
        "|",
        ["a", "=", 1],
        "!",
        ["b.c", "child_of", [2, 3]],
        ["d", "ilike", "x"]
    ]);
    let domain = DomainParser::parse(&source).unwrap();
    assert_eq!(DomainParser::parse(&domain.to_json()).unwrap(), domain);
}

#[tokio::test]
async fn parent_path_follows_creates_and_moves() {
    let database =
        TestDatabase::synchronized("orm2_hierarchy", &[&HIERARCHICAL], &["catalog"]).await;
    let field = database
        .registry
        .model("product.category")
        .unwrap()
        .field("parent_path")
        .unwrap()
        .clone();
    assert_eq!(field.index, FieldIndex::Prefix);
    let mut environment = database.environment().await;
    let all = create(&mut environment, "All", None).await;
    let goods = create(&mut environment, "Goods", Some(all)).await;
    let services = create(&mut environment, "Services", Some(all)).await;
    let food = create(&mut environment, "Food", Some(goods)).await;
    assert_eq!(
        path(&mut environment, food).await,
        format!("{all}/{goods}/{food}/")
    );

    let items = environment
        .create(
            "product.item",
            vec![
                FieldValues::new()
                    .with("name", "Apple")
                    .with("categ_id", food),
                FieldValues::new()
                    .with("name", "Repair")
                    .with("categ_id", services),
            ],
        )
        .await
        .unwrap();

    let mut children = search(
        &mut environment,
        "product.category",
        json!([["id", "child_of", goods]]),
    )
    .await;
    children.sort();
    assert_eq!(children, [goods, food]);
    assert_eq!(
        search(
            &mut environment,
            "product.category",
            json!([["id", "child_of", [food, services]]])
        )
        .await
        .len(),
        2
    );
    let mut parents = search(
        &mut environment,
        "product.category",
        json!([["id", "parent_of", food]]),
    )
    .await;
    parents.sort();
    assert_eq!(parents, [all, goods, food]);
    assert_eq!(
        search(
            &mut environment,
            "product.item",
            json!([["categ_id", "child_of", goods]])
        )
        .await,
        &items.ids()[..1]
    );
    assert_eq!(
        search(
            &mut environment,
            "product.item",
            json!([["categ_id.parent_id", "child_of", all]])
        )
        .await,
        items.ids(),
        "a relational path leads to the hierarchy"
    );
    assert_eq!(
        search(
            &mut environment,
            "product.item",
            json!(["!", ["categ_id", "child_of", goods]])
        )
        .await,
        &items.ids()[1..]
    );

    environment
        .browse("product.category", vec![goods])
        .write(
            &mut environment,
            FieldValues::new().with("parent_id", services),
        )
        .await
        .unwrap();
    assert_eq!(
        path(&mut environment, food).await,
        format!("{all}/{services}/{goods}/{food}/"),
        "descendants move with their parent"
    );
    let error = environment
        .browse("product.category", vec![all])
        .write(&mut environment, FieldValues::new().with("parent_id", food))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("own ancestors"));

    environment
        .browse("product.category", vec![goods, food])
        .write(
            &mut environment,
            FieldValues::new().with("parent_id", Value::Null),
        )
        .await
        .unwrap();
    assert_eq!(path(&mut environment, goods).await, format!("{goods}/"));
    assert_eq!(path(&mut environment, food).await, format!("{food}/"));
    assert!(
        environment
            .browse("product.category", vec![goods])
            .write(
                &mut environment,
                FieldValues::new().with("parent_path", "1/")
            )
            .await
            .is_err(),
        "the path is maintained by the ORM"
    );
}

#[tokio::test]
async fn maintaining_a_thousand_records_stays_set_based() {
    let database =
        TestDatabase::synchronized("orm2_hierarchy_budget", &[&HIERARCHICAL], &["catalog"]).await;
    let mut environment = database.environment().await;
    let root = create(&mut environment, "Root", None).await;
    let branches: Vec<FieldValues> = (0..10)
        .map(|position| {
            FieldValues::new()
                .with("name", format!("Branch {position}"))
                .with("parent_id", root)
        })
        .collect();
    let branches = environment
        .create("product.category", branches)
        .await
        .unwrap();
    let leaves: Vec<FieldValues> = (0..989)
        .map(|position| {
            FieldValues::new()
                .with("name", format!("Leaf {position}"))
                .with("parent_id", branches.ids()[position % 10])
        })
        .collect();
    let before = environment.query_count();
    let leaves = environment
        .create("product.category", leaves)
        .await
        .unwrap();
    assert_eq!(
        environment.query_count() - before,
        2,
        "INSERT, then one path UPDATE"
    );

    let before = environment.query_count();
    environment
        .browse("product.category", branches.ids()[1..5].to_vec())
        .write(
            &mut environment,
            FieldValues::new().with("parent_id", branches.ids()[0]),
        )
        .await
        .unwrap();
    assert_eq!(
        environment.query_count() - before,
        3,
        "cycle check, UPDATE of the parent, one UPDATE of every moved subtree"
    );
    let leaf = leaves.ids()[1];
    assert_eq!(
        path(&mut environment, leaf).await,
        format!("{root}/{}/{}/{leaf}/", branches.ids()[0], branches.ids()[1])
    );

    let before = environment.query_count();
    let under_first = search(
        &mut environment,
        "product.category",
        json!([["id", "child_of", branches.ids()[0]]]),
    )
    .await;
    assert_eq!(
        environment.query_count() - before,
        2,
        "read the path, then search"
    );
    assert_eq!(under_first.len(), 5 + 99 * 5);
}

#[tokio::test]
async fn enabling_parent_store_on_existing_data_computes_the_paths() {
    let plain = CatalogModule {
        parent_store: false,
    };
    let database =
        TestDatabase::synchronized("orm2_hierarchy_rebuild", &[&plain], &["catalog"]).await;
    let mut environment = database.environment().await;
    let root = create(&mut environment, "Root", None).await;
    let child = create(&mut environment, "Child", Some(root)).await;
    let grandchild = create(&mut environment, "Grandchild", Some(child)).await;
    environment.commit().await.unwrap();

    let registry =
        Arc::new(RegistryBuilder::build(&[&HIERARCHICAL], &["catalog".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry, &database.pool).await.unwrap();
    SchemaSynchronizer::synchronize(&mut environment)
        .await
        .unwrap();
    assert_eq!(
        path(&mut environment, grandchild).await,
        format!("{root}/{child}/{grandchild}/")
    );
}

#[tokio::test]
async fn parent_store_needs_a_many2one_to_itself() {
    struct BrokenModule;
    impl Module for BrokenModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new("broken", "1.0.0", "Broken")
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(
                ModelDefinition::new("broken.node", "Node")
                    .parent_store()
                    .parent_name("up_id")
                    .field(FieldDefinition::integer("up_id")),
            );
        }
    }
    let error = RegistryBuilder::build(&[&BrokenModule], &["broken".to_owned()])
        .err()
        .unwrap();
    assert!(
        error.to_string().contains("parent_store needs `up_id`"),
        "{error}"
    );
}
