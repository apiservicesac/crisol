use std::sync::Arc;

use crate::support::TestDatabase;
use crisol_core::{
    CrisolError, Domain, DomainOperator, FieldComputer, FieldDefinition, FieldInverse, FieldSearch,
    FieldValues, ModelDefinition, ModuleManifest, Value,
};
use crisol_orm::{Module, RegistryBuilder, SearchOptions};

/// `kind`: `company` for companies, `person` otherwise (Odoo's `company_type`).
struct ContactKind;

impl FieldComputer for ContactKind {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let is_company = matches!(record.get("is_company"), Some(Value::Boolean(true)));
        Ok(Value::from(if is_company { "company" } else { "person" }))
    }
}

impl FieldInverse for ContactKind {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError> {
        let is_company = values.get("kind").and_then(Value::as_text) == Some("company");
        Ok(FieldValues::new().with("is_company", is_company))
    }
}

impl FieldSearch for ContactKind {
    fn search(
        &self,
        operator: DomainOperator,
        value: &serde_json::Value,
    ) -> Result<Domain, CrisolError> {
        let wanted = value.as_str() == Some("company");
        let is_company = match operator {
            DomainOperator::Equal => wanted,
            DomainOperator::NotEqual => !wanted,
            _ => {
                return Err(CrisolError::InvalidDomain("kind takes = and !=".to_owned()));
            }
        };
        Ok(Domain::condition(
            "is_company",
            DomainOperator::Equal,
            is_company.into(),
        ))
    }
}

/// `nickname`: the name in lower case, unless someone wrote another one.
struct Nickname;

impl FieldComputer for Nickname {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(record
            .get("name")
            .and_then(Value::as_text)
            .map_or(Value::Null, |name| Value::from(name.to_lowercase())))
    }
}

/// `lang`: the parent's language when there is a parent, else the record's
/// own (Odoo's `res.partner._compute_lang`).
struct LanguageFromParent;

impl FieldComputer for LanguageFromParent {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let has_parent = record
            .get("parent_id")
            .and_then(Value::as_integer)
            .is_some();
        let parent_language = record
            .get("parent_id.lang")
            .filter(|value| !value.is_null());
        Ok(match (has_parent, parent_language) {
            (true, Some(language)) => language.clone(),
            _ => record.get("lang").cloned().unwrap_or(Value::Null),
        })
    }
}

/// `parent_name`: the name of the parent, read through the path.
struct ParentName;

impl FieldComputer for ParentName {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(record.get("parent_id.name").cloned().unwrap_or(Value::Null))
    }
}

/// `label`: the name followed by the kind, computed from another computed field.
struct ContactLabel;

impl FieldComputer for ContactLabel {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let text = |field: &str| record.get(field).and_then(Value::as_text).unwrap_or("");
        Ok(Value::from(format!("{} ({})", text("name"), text("kind"))))
    }
}

/// `vip`: whether the comma separated `tags` hold `vip`; writing it adds
/// or removes that tag and keeps the record's others.
struct VipTag;

impl VipTag {
    fn tags(values: &FieldValues) -> Vec<String> {
        values
            .get("tags")
            .and_then(Value::as_text)
            .unwrap_or("")
            .split(',')
            .filter(|tag| !tag.is_empty() && *tag != "vip")
            .map(str::to_owned)
            .collect()
    }
}

impl FieldComputer for VipTag {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let tags = record.get("tags").and_then(Value::as_text).unwrap_or("");
        Ok(Value::Boolean(tags.split(',').any(|tag| tag == "vip")))
    }
}

impl FieldInverse for VipTag {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError> {
        let mut tags = Self::tags(values);
        if matches!(values.get("vip"), Some(Value::Boolean(true))) {
            tags.push("vip".to_owned());
        }
        Ok(FieldValues::new().with("tags", tags.join(",")))
    }
}

/// `secret_word`: a value that only lives in a form, as the password of an
/// identity check: it depends on the record's id, reads empty and keeps
/// nothing when written.
struct FormOnlyWord;

impl FieldComputer for FormOnlyWord {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let _ = record;
        Ok(Value::Null)
    }
}

impl FieldInverse for FormOnlyWord {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError> {
        let _ = values;
        Ok(FieldValues::new())
    }
}

struct ContactModule;

impl Module for ContactModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("contacts", "1.0.0", "Computed contacts")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("x.contact", "Contact")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::boolean("is_company").default(false))
                .field(FieldDefinition::many2one("parent_id", "x.contact"))
                .field(
                    FieldDefinition::char("lang")
                        .computed(
                            &["parent_id", "parent_id.lang", "lang"],
                            Arc::new(LanguageFromParent),
                        )
                        .store()
                        .writable(),
                )
                .field(
                    FieldDefinition::char("parent_name")
                        .computed(&["parent_id.name"], Arc::new(ParentName)),
                )
                .field(
                    FieldDefinition::selection(
                        "kind",
                        &[("person", "Person"), ("company", "Company")],
                    )
                    .computed(&["is_company"], Arc::new(ContactKind))
                    .inverse(Arc::new(ContactKind))
                    .search(Arc::new(ContactKind)),
                )
                .field(
                    FieldDefinition::char("nickname")
                        .computed(&["name"], Arc::new(Nickname))
                        .store()
                        .writable(),
                )
                .field(
                    FieldDefinition::char("label")
                        .computed(&["name", "kind"], Arc::new(ContactLabel)),
                )
                .field(FieldDefinition::char("tags"))
                .field(
                    FieldDefinition::boolean("vip")
                        .computed(&["tags"], Arc::new(VipTag))
                        .inverse(Arc::new(VipTag)),
                )
                .field(
                    FieldDefinition::char("secret_word")
                        .computed(&["id"], Arc::new(FormOnlyWord))
                        .inverse(Arc::new(FormOnlyWord)),
                ),
        );
        registry.model(
            ModelDefinition::new("x.member", "Member")
                .inherits("x.contact", "contact_id")
                .field(FieldDefinition::char("login")),
        );
    }
}

async fn database(name: &str) -> TestDatabase {
    TestDatabase::synchronized(name, &[&ContactModule], &["contacts"]).await
}

#[tokio::test]
async fn computed_fields_without_store_have_no_column_and_compute_on_read() {
    let database = database("orm2_computed_on_read").await;
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns WHERE table_name = 'x_contact'",
    )
    .fetch_all(&database.pool)
    .await
    .unwrap();
    assert!(
        !columns
            .iter()
            .any(|column| column == "kind" || column == "label")
    );

    let mut environment = database.environment().await;
    let contacts = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new()
                    .with("name", "Acme")
                    .with("is_company", true),
                FieldValues::new().with("name", "Ann"),
            ],
        )
        .await
        .unwrap();
    let before = environment.query_count();
    let rows = contacts.read(&mut environment, &["label"]).await.unwrap();
    assert_eq!(
        environment.query_count() - before,
        1,
        "one read of the dependencies, computed ones included"
    );
    assert_eq!(rows[0].get("label"), Some(&Value::from("Acme (company)")));
    assert_eq!(rows[1].get("label"), Some(&Value::from("Ann (person)")));

    contacts
        .write(
            &mut environment,
            FieldValues::new().with("is_company", true),
        )
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["kind", "name"])
        .await
        .unwrap();
    assert_eq!(rows[1].get("kind"), Some(&Value::from("company")));
}

#[tokio::test]
async fn computed_fields_without_store_are_read_through_delegation() {
    let database = database("orm2_computed_delegated").await;
    let mut environment = database.environment().await;
    let members = environment
        .create(
            "x.member",
            vec![FieldValues::new().with("name", "Bob").with("login", "bob")],
        )
        .await
        .unwrap();
    let rows = members
        .read(&mut environment, &["kind", "label"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("kind"), Some(&Value::from("person")));
    assert_eq!(rows[0].get("label"), Some(&Value::from("Bob (person)")));
}

#[tokio::test]
async fn computed_fields_without_store_refuse_writes_searches_and_ordering() {
    let database = database("orm2_computed_refusals").await;
    let mut environment = database.environment().await;
    let contacts = environment
        .create("x.contact", vec![FieldValues::new().with("name", "Acme")])
        .await
        .unwrap();
    assert!(
        contacts
            .write(&mut environment, FieldValues::new().with("label", "x"))
            .await
            .is_err()
    );
    let domain = Domain::condition("label", DomainOperator::Equal, "Acme".into());
    assert!(
        environment
            .search("x.contact", &domain, &SearchOptions::default())
            .await
            .is_err()
    );
    let ordered = SearchOptions {
        order: Some("label".to_owned()),
        ..SearchOptions::default()
    };
    assert!(
        environment
            .search("x.contact", &Domain::all(), &ordered)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn computed_fields_with_an_inverse_write_the_fields_they_come_from() {
    let database = database("orm2_computed_inverse").await;
    let mut environment = database.environment().await;
    let contacts = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new()
                    .with("name", "Acme")
                    .with("kind", "company"),
            ],
        )
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["is_company", "kind"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("is_company"), Some(&Value::Boolean(true)));
    assert_eq!(rows[0].get("kind"), Some(&Value::from("company")));

    contacts
        .write(&mut environment, FieldValues::new().with("kind", "person"))
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["is_company"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("is_company"), Some(&Value::Boolean(false)));
    assert!(
        contacts
            .write(&mut environment, FieldValues::new().with("kind", "robot"))
            .await
            .is_err(),
        "the options of the computed field are checked"
    );

    let members = environment
        .create(
            "x.member",
            vec![FieldValues::new().with("name", "Bob").with("login", "bob")],
        )
        .await
        .unwrap();
    members
        .write(&mut environment, FieldValues::new().with("kind", "company"))
        .await
        .unwrap();
    let rows = members
        .read(&mut environment, &["is_company", "kind"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("is_company"), Some(&Value::Boolean(true)));
    assert_eq!(rows[0].get("kind"), Some(&Value::from("company")));
}

#[tokio::test]
async fn inverses_read_the_fields_a_write_lacks_from_each_record() {
    let database = database("orm2_computed_inverse_inputs").await;
    let mut environment = database.environment().await;
    let contacts = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new().with("name", "Ann").with("tags", "new"),
                FieldValues::new()
                    .with("name", "Bob")
                    .with("tags", "old,vip"),
            ],
        )
        .await
        .unwrap();
    let tags = |rows: Vec<FieldValues>| -> Vec<String> {
        rows.iter()
            .map(|row| {
                row.get("tags")
                    .and_then(Value::as_text)
                    .unwrap_or("")
                    .to_owned()
            })
            .collect()
    };

    contacts
        .write(&mut environment, FieldValues::new().with("vip", true))
        .await
        .unwrap();
    let rows = contacts.read(&mut environment, &["tags"]).await.unwrap();
    assert_eq!(
        tags(rows),
        ["new,vip", "old,vip"],
        "each record's inverse keeps its own tags"
    );

    contacts
        .write(&mut environment, FieldValues::new().with("vip", false))
        .await
        .unwrap();
    let rows = contacts.read(&mut environment, &["tags"]).await.unwrap();
    assert_eq!(tags(rows), ["new", "old"]);
}

#[tokio::test]
async fn writable_stored_computed_fields_keep_written_values_until_a_dependency_changes() {
    let database = database("orm2_computed_writable").await;
    let mut environment = database.environment().await;
    let contacts = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new().with("name", "Ann"),
                FieldValues::new()
                    .with("name", "Bob")
                    .with("nickname", "bobby"),
            ],
        )
        .await
        .unwrap();
    let nicknames = |rows: Vec<FieldValues>| -> Vec<Value> {
        rows.iter()
            .map(|row| row.get("nickname").cloned().unwrap_or(Value::Null))
            .collect()
    };
    let rows = contacts
        .read(&mut environment, &["nickname"])
        .await
        .unwrap();
    assert_eq!(nicknames(rows), [Value::from("ann"), Value::from("bobby")]);

    contacts
        .write(&mut environment, FieldValues::new().with("nickname", "pal"))
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["nickname"])
        .await
        .unwrap();
    assert_eq!(nicknames(rows), [Value::from("pal"), Value::from("pal")]);

    contacts
        .write(
            &mut environment,
            FieldValues::new()
                .with("name", "Cy")
                .with("nickname", "cee"),
        )
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["nickname"])
        .await
        .unwrap();
    assert_eq!(nicknames(rows), [Value::from("cee"), Value::from("cee")]);

    contacts
        .write(&mut environment, FieldValues::new().with("name", "Dee"))
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["nickname"])
        .await
        .unwrap();
    assert_eq!(nicknames(rows), [Value::from("dee"), Value::from("dee")]);
}

#[tokio::test]
async fn computed_fields_depend_on_fields_of_linked_records() {
    let database = database("orm2_computed_paths").await;
    let mut environment = database.environment().await;
    let companies = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new()
                    .with("name", "Acme")
                    .with("lang", "es_PE"),
                FieldValues::new()
                    .with("name", "Beta")
                    .with("lang", "fr_FR"),
            ],
        )
        .await
        .unwrap();
    let (acme, beta) = (companies.ids()[0], companies.ids()[1]);
    let people = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new()
                    .with("name", "Ann")
                    .with("parent_id", acme),
                FieldValues::new()
                    .with("name", "Bob")
                    .with("parent_id", acme)
                    .with("lang", "de_DE"),
                FieldValues::new().with("name", "Cy").with("lang", "it_IT"),
            ],
        )
        .await
        .unwrap();
    let languages = |rows: &[FieldValues]| -> Vec<Value> {
        rows.iter()
            .map(|row| row.get("lang").cloned().unwrap_or(Value::Null))
            .collect()
    };
    let rows = people
        .read(&mut environment, &["lang", "parent_name"])
        .await
        .unwrap();
    assert_eq!(
        languages(&rows),
        [
            Value::from("es_PE"),
            Value::from("de_DE"),
            Value::from("it_IT")
        ],
        "taken from the parent unless given"
    );
    assert_eq!(rows[0].get("parent_name"), Some(&Value::from("Acme")));
    assert_eq!(rows[2].get("parent_name"), Some(&Value::Null));

    people
        .write(&mut environment, FieldValues::new().with("parent_id", beta))
        .await
        .unwrap();
    let rows = people.read(&mut environment, &["lang"]).await.unwrap();
    assert_eq!(
        languages(&rows),
        [
            Value::from("fr_FR"),
            Value::from("fr_FR"),
            Value::from("fr_FR")
        ],
        "a new parent brings its language"
    );

    companies
        .write(&mut environment, FieldValues::new().with("lang", "en_US"))
        .await
        .unwrap();
    let rows = people.read(&mut environment, &["lang"]).await.unwrap();
    assert_eq!(
        rows[0].get("lang"),
        Some(&Value::from("fr_FR")),
        "only the link triggers, as Odoo's depends('parent_id')"
    );
}

#[tokio::test]
async fn computed_fields_without_store_are_searched_through_their_search_method() {
    let database = database("orm2_computed_search").await;
    let mut environment = database.environment().await;
    let contacts = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new()
                    .with("name", "Acme")
                    .with("is_company", true),
                FieldValues::new().with("name", "Ann"),
            ],
        )
        .await
        .unwrap();
    environment
        .create(
            "x.member",
            vec![FieldValues::new().with("name", "Bob").with("login", "bob")],
        )
        .await
        .unwrap();
    let companies = environment
        .search(
            "x.contact",
            &Domain::condition("kind", DomainOperator::Equal, "company".into()),
            &SearchOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(companies.ids(), &contacts.ids()[..1]);
    let members = environment
        .search(
            "x.member",
            &Domain::condition("kind", DomainOperator::NotEqual, "company".into()),
            &SearchOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(members.len(), 1, "through delegation too");
}

#[tokio::test]
async fn onchange_applies_the_inverse_and_recomputes_without_writing() {
    let database = database("orm2_computed_onchange").await;
    let mut environment = database.environment().await;
    let parents = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new()
                    .with("name", "Acme")
                    .with("lang", "es_PE"),
            ],
        )
        .await
        .unwrap();
    let form = FieldValues::new()
        .with("name", "Ann")
        .with("is_company", false)
        .with("kind", "company");
    let changed = environment
        .onchange("x.contact", form.clone(), Some("kind"))
        .await
        .unwrap();
    assert_eq!(changed.get("is_company"), Some(&Value::Boolean(true)));
    assert_eq!(changed.get("label"), Some(&Value::from("Ann (company)")));
    assert!(!changed.contains("kind"));

    let form = form.with("parent_id", parents.ids()[0]);
    let changed = environment
        .onchange("x.contact", form, Some("parent_id"))
        .await
        .unwrap();
    assert_eq!(changed.get("lang"), Some(&Value::from("es_PE")));
    assert_eq!(changed.get("parent_name"), Some(&Value::from("Acme")));
    assert_eq!(
        environment
            .search_count("x.contact", &Domain::all())
            .await
            .unwrap(),
        1
    );

    let new_record = environment
        .onchange("x.contact", FieldValues::new().with("name", "Bo"), None)
        .await
        .unwrap();
    assert_eq!(new_record.get("is_company"), Some(&Value::Boolean(false)));
    assert_eq!(new_record.get("kind"), Some(&Value::from("person")));
    assert_eq!(new_record.get("label"), Some(&Value::from("Bo (person)")));
    assert!(!new_record.contains("name"));
}

#[tokio::test]
async fn an_inverse_depending_on_the_id_is_written_without_writing_the_id() {
    let database = database("orm2_computed_inverse_on_id").await;
    let mut environment = database.environment().await;
    let contacts = environment
        .create("x.contact", vec![FieldValues::new().with("name", "Ann")])
        .await
        .unwrap();
    contacts
        .write(
            &mut environment,
            FieldValues::new().with("secret_word", "swordfish"),
        )
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["secret_word"])
        .await
        .unwrap();
    assert_eq!(
        rows[0].get("secret_word"),
        Some(&Value::Null),
        "nothing is kept"
    );
}
