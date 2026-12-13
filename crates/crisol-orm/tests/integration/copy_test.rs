use crate::support::TestDatabase;
use crisol_core::{FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Value};
use crisol_orm::{Environment, Module, RegistryBuilder};

struct LibraryModule;

impl Module for LibraryModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("library", "1.0.0", "Library")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("library.tag", "Tag")
                .field(FieldDefinition::char("name").required()),
        );
        registry.model(
            ModelDefinition::new("library.shelf", "Shelf")
                .field(FieldDefinition::char("name").required())
                .field(FieldDefinition::char("code").copy(false))
                .field(FieldDefinition::many2many(
                    "tag_ids",
                    "library.tag",
                    "library_shelf_tag_rel",
                    "shelf_id",
                    "tag_id",
                ))
                .field(FieldDefinition::one2many("book_ids", "library.book", "shelf_id").copy(true))
                .field(FieldDefinition::one2many(
                    "loan_ids",
                    "library.loan",
                    "shelf_id",
                )),
        );
        registry.model(
            ModelDefinition::new("library.book", "Book")
                .field(FieldDefinition::char("title").required())
                .field(FieldDefinition::many2one("shelf_id", "library.shelf")),
        );
        registry.model(
            ModelDefinition::new("library.loan", "Loan")
                .field(FieldDefinition::char("reader").required())
                .field(FieldDefinition::many2one("shelf_id", "library.shelf")),
        );
        registry.model(
            ModelDefinition::new("library.person", "Person")
                .field(FieldDefinition::char("name").required())
                .field(FieldDefinition::char("email")),
        );
        registry.model(
            ModelDefinition::new("library.librarian", "Librarian")
                .inherits("library.person", "person_id")
                .field(FieldDefinition::many2one("person_id", "library.person").required())
                .field(FieldDefinition::char("badge")),
        );
    }
}

async fn library(label: &str) -> (TestDatabase, Environment) {
    let database = TestDatabase::synchronized(label, &[&LibraryModule], &["library"]).await;
    let environment = database.environment().await;
    (database, environment)
}

async fn first(environment: &mut Environment, model: &str, values: FieldValues) -> i64 {
    environment.create(model, vec![values]).await.unwrap().ids()[0]
}

#[tokio::test]
async fn a_copy_keeps_copied_fields_and_children_and_skips_the_rest() {
    let (_database, mut environment) = library("orm_copy_fields").await;
    let tag = first(
        &mut environment,
        "library.tag",
        FieldValues::new().with("name", "Novels"),
    )
    .await;
    let shelf = first(
        &mut environment,
        "library.shelf",
        FieldValues::new()
            .with("name", "North")
            .with("code", "N-1")
            .with("tag_ids", Value::Ids(vec![tag])),
    )
    .await;
    first(
        &mut environment,
        "library.book",
        FieldValues::new()
            .with("title", "Ficciones")
            .with("shelf_id", shelf),
    )
    .await;
    first(
        &mut environment,
        "library.loan",
        FieldValues::new()
            .with("reader", "Ana")
            .with("shelf_id", shelf),
    )
    .await;

    let copy = environment
        .browse("library.shelf", vec![shelf])
        .copy(&mut environment, &FieldValues::new())
        .await
        .unwrap();
    assert_eq!(copy.len(), 1);
    assert_ne!(copy.ids()[0], shelf);
    let row = &copy
        .read(
            &mut environment,
            &["name", "code", "tag_ids", "book_ids", "loan_ids"],
        )
        .await
        .unwrap()[0];
    assert_eq!(row.get("name"), Some(&Value::from("North")));
    assert_eq!(row.get("code"), Some(&Value::Null));
    assert_eq!(row.get("tag_ids"), Some(&Value::Ids(vec![tag])));
    assert_eq!(row.get("loan_ids"), Some(&Value::Ids(Vec::new())));
    let Some(Value::Ids(books)) = row.get("book_ids") else {
        panic!("no books: {row:?}");
    };
    assert_eq!(books.len(), 1);
    let original = &environment
        .browse("library.shelf", vec![shelf])
        .read(&mut environment, &["book_ids"])
        .await
        .unwrap()[0];
    assert_ne!(original.get("book_ids"), row.get("book_ids"));
    let book = &environment
        .browse("library.book", books.clone())
        .read(&mut environment, &["title", "shelf_id"])
        .await
        .unwrap()[0];
    assert_eq!(book.get("title"), Some(&Value::from("Ficciones")));
    assert_eq!(
        book.get("shelf_id").and_then(Value::as_integer),
        Some(copy.ids()[0])
    );
}

#[tokio::test]
async fn default_values_win_over_the_copied_ones() {
    let (_database, mut environment) = library("orm_copy_default").await;
    let first_shelf = first(
        &mut environment,
        "library.shelf",
        FieldValues::new().with("name", "North"),
    )
    .await;
    let second_shelf = first(
        &mut environment,
        "library.shelf",
        FieldValues::new().with("name", "South"),
    )
    .await;
    let copies = environment
        .browse("library.shelf", vec![first_shelf, second_shelf])
        .copy(&mut environment, &FieldValues::new().with("code", "COPY"))
        .await
        .unwrap();
    let rows = copies
        .read(&mut environment, &["name", "code"])
        .await
        .unwrap();
    let names: Vec<_> = rows.iter().map(|row| row.get("name").cloned()).collect();
    assert_eq!(
        names,
        vec![Some(Value::from("North")), Some(Value::from("South"))]
    );
    assert!(
        rows.iter()
            .all(|row| row.get("code") == Some(&Value::from("COPY")))
    );
}

#[tokio::test]
async fn a_copy_through_a_delegation_gets_its_own_parent() {
    let (_database, mut environment) = library("orm_copy_delegation").await;
    let librarian = first(
        &mut environment,
        "library.librarian",
        FieldValues::new()
            .with("name", "Rosa")
            .with("email", "rosa@library.test")
            .with("badge", "B-7"),
    )
    .await;
    let copy = environment
        .browse("library.librarian", vec![librarian])
        .copy(&mut environment, &FieldValues::new())
        .await
        .unwrap();
    let rows = environment
        .browse("library.librarian", vec![librarian, copy.ids()[0]])
        .read(&mut environment, &["name", "email", "badge", "person_id"])
        .await
        .unwrap();
    assert_eq!(rows[1].get("name"), Some(&Value::from("Rosa")));
    assert_eq!(
        rows[1].get("email"),
        Some(&Value::from("rosa@library.test"))
    );
    assert_eq!(rows[1].get("badge"), Some(&Value::from("B-7")));
    assert_ne!(rows[0].get("person_id"), rows[1].get("person_id"));
}
