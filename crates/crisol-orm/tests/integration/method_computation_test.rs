use std::sync::Arc;

use crate::support::TestDatabase;
use crisol_core::{
    BoxFuture, Domain, DomainOperator, FieldDefinition, FieldValues, ModelDefinition,
    ModuleManifest, Value,
};
use crisol_orm::{
    ComputeArguments, Environment, MethodDefinition, MethodExposure, MethodHandler, Module,
    NextMethod, OrmError, RecordSet, RegistryBuilder, SearchOptions,
};
use rust_decimal::Decimal;

/// `active_language_count`: how many languages are active, read through the
/// environment (Odoo's `res.partner._compute_active_lang_count`).
struct ActiveLanguageCount;

impl MethodHandler for ActiveLanguageCount {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        _records: RecordSet,
        arguments: serde_json::Value,
        _next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>> {
        Box::pin(async move {
            let count = environment
                .search_count(
                    "x.language",
                    &Domain::condition("active", DomainOperator::Equal, true.into()),
                )
                .await?;
            let records = ComputeArguments::records(&arguments).to_vec();
            Ok(serde_json::Value::Array(
                records.iter().map(|_| serde_json::json!(count)).collect(),
            ))
        })
    }
}

/// `same_name_id`: another contact with the same name, the record itself
/// left out (Odoo's `same_vat_partner_id`).
struct SameNameContact;

impl MethodHandler for SameNameContact {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        _records: RecordSet,
        arguments: serde_json::Value,
        _next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>> {
        Box::pin(async move {
            let records = ComputeArguments::records(&arguments).to_vec();
            let mut answer = Vec::with_capacity(records.len());
            for record in records {
                let Some(name) = record["name"].as_str() else {
                    answer.push(serde_json::Value::Bool(false));
                    continue;
                };
                let mut domain = Domain::condition("name", DomainOperator::Equal, name.into());
                if let Some(id) = record["id"].as_i64() {
                    domain =
                        domain.and(Domain::condition("id", DomainOperator::NotEqual, id.into()));
                }
                let found = environment
                    .search("x.contact", &domain, &SearchOptions::new().limit(1))
                    .await?;
                answer.push(
                    found
                        .ids()
                        .first()
                        .map_or(serde_json::Value::Bool(false), |id| serde_json::json!(id)),
                );
            }
            Ok(serde_json::Value::Array(answer))
        })
    }
}

/// The base rate every `x.rate` is relative to, kept on `x.setting`.
struct BaseRate;

impl BaseRate {
    async fn read(environment: &mut Environment) -> Result<Decimal, crisol_orm::OrmError> {
        let rows = environment
            .search_read(
                "x.setting",
                &Domain::all(),
                &["base_rate"],
                &SearchOptions::new().limit(1),
            )
            .await?;
        Ok(rows
            .first()
            .and_then(|row| row.get("base_rate"))
            .and_then(Value::as_decimal)
            .unwrap_or(Decimal::ONE))
    }
}

/// `company_rate = rate / base rate` (Odoo's `_compute_company_rate`).
struct CompanyRate;

impl MethodHandler for CompanyRate {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        _records: RecordSet,
        arguments: serde_json::Value,
        _next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>> {
        Box::pin(async move {
            let base = BaseRate::read(environment).await?;
            let records = ComputeArguments::records(&arguments).to_vec();
            Ok(serde_json::Value::Array(
                records
                    .iter()
                    .map(|record| {
                        let rate = record["rate"]
                            .as_str()
                            .and_then(|text| text.parse::<Decimal>().ok())
                            .unwrap_or(Decimal::ONE);
                        serde_json::json!((rate / base).normalize().to_string())
                    })
                    .collect(),
            ))
        })
    }
}

/// `rate = company_rate × base rate` (Odoo's `_inverse_company_rate`).
struct CompanyRateInverse;

impl MethodHandler for CompanyRateInverse {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        _records: RecordSet,
        arguments: serde_json::Value,
        _next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>> {
        Box::pin(async move {
            let base = BaseRate::read(environment).await?;
            let company_rate = ComputeArguments::values(&arguments)["company_rate"]
                .as_str()
                .and_then(|text| text.parse::<Decimal>().ok())
                .unwrap_or(Decimal::ONE);
            Ok(serde_json::json!({ "rate": (company_rate * base).normalize().to_string() }))
        })
    }
}

/// `onchange_name`: a form whose name changes gets the language its suffix
/// names (`Ann (es_PE)` → `es_PE`), as Odoo's `@api.onchange('name')`.
struct NameOnchange;

impl MethodHandler for NameOnchange {
    fn call<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _records: RecordSet,
        arguments: serde_json::Value,
        _next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>> {
        Box::pin(async move {
            let name = ComputeArguments::values(&arguments)["name"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            let language = name
                .split_once('(')
                .map(|(_, rest)| rest.trim_end_matches(')').to_owned());
            Ok(match language {
                Some(language) => serde_json::json!({ "lang": language }),
                None => serde_json::json!({}),
            })
        })
    }
}

/// An override of `compute_active_language_count` in another module: one
/// more than the original, as an Odoo module calling `super()`.
struct ActiveLanguageCountPlusOne;

impl MethodHandler for ActiveLanguageCountPlusOne {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
        next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>> {
        Box::pin(async move {
            let original = next.call(environment, records, arguments).await?;
            Ok(serde_json::Value::Array(
                original
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|count| serde_json::json!(count.as_i64().unwrap_or_default() + 1))
                    .collect(),
            ))
        })
    }
}

struct EnvironmentComputeModule;

impl EnvironmentComputeModule {
    fn private(handler: Arc<dyn MethodHandler>, label: &str) -> MethodDefinition {
        MethodDefinition::new(handler, MethodExposure::Private, label)
    }
}

impl Module for EnvironmentComputeModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(
            "environment_computes",
            "1.0.0",
            "Computes reading other records",
        )
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("x.language", "Language")
                .field(FieldDefinition::char("code"))
                .field(FieldDefinition::boolean("active").default(true)),
        );
        registry.model(
            ModelDefinition::new("x.contact", "Contact")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::char("lang"))
                .field(
                    FieldDefinition::integer("active_language_count")
                        .computed_by_method(&["lang"], "compute_active_language_count"),
                )
                .field(
                    FieldDefinition::integer("language_count_at_save")
                        .computed_by_method(&["lang"], "compute_active_language_count")
                        .store(),
                )
                .field(
                    FieldDefinition::many2one("same_name_id", "x.contact")
                        .computed_by_method(&["name"], "compute_same_name"),
                )
                .onchange(&["name"], "onchange_name"),
        );
        registry.model(
            ModelDefinition::new("x.setting", "Setting")
                .field(FieldDefinition::monetary("base_rate")),
        );
        registry.model(
            ModelDefinition::new("x.rate", "Rate")
                .field(FieldDefinition::monetary("rate"))
                .field(
                    FieldDefinition::monetary("company_rate")
                        .computed_by_method(&["rate"], "compute_company_rate")
                        .inverse_method("inverse_company_rate"),
                ),
        );
        registry.method(
            "x.contact",
            "compute_active_language_count",
            Self::private(Arc::new(ActiveLanguageCount), "Active languages"),
        );
        registry.method(
            "x.contact",
            "compute_same_name",
            Self::private(Arc::new(SameNameContact), "Contact with the same name"),
        );
        registry.method(
            "x.contact",
            "onchange_name",
            Self::private(Arc::new(NameOnchange), "Language from the name"),
        );
        registry.method(
            "x.rate",
            "compute_company_rate",
            Self::private(Arc::new(CompanyRate), "Company rate"),
        );
        registry.method(
            "x.rate",
            "inverse_company_rate",
            Self::private(Arc::new(CompanyRateInverse), "Rate from the company rate"),
        );
    }
}

struct PlusOneModule;

impl Module for PlusOneModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("plus_one", "1.0.0", "Overrides a compute method")
            .depends(&["environment_computes"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.override_method(
            "x.contact",
            "compute_active_language_count",
            Arc::new(ActiveLanguageCountPlusOne),
        );
    }
}

async fn database(name: &str) -> TestDatabase {
    TestDatabase::synchronized(
        name,
        &[&EnvironmentComputeModule],
        &["environment_computes"],
    )
    .await
}

async fn languages(environment: &mut Environment, active: &[bool]) -> RecordSet {
    environment
        .create(
            "x.language",
            active
                .iter()
                .enumerate()
                .map(|(position, active)| {
                    FieldValues::new()
                        .with("code", format!("l{position}"))
                        .with("active", *active)
                })
                .collect(),
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn a_compute_method_reads_other_records_at_each_read() {
    let database = database("orm2_method_compute_read").await;
    let mut environment = database.environment().await;
    let languages = languages(&mut environment, &[true, false]).await;
    let contacts = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new().with("name", "Ann"),
                FieldValues::new().with("name", "Bob"),
            ],
        )
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["active_language_count"])
        .await
        .unwrap();
    assert_eq!(
        rows[0].get("active_language_count"),
        Some(&Value::Integer(1))
    );
    assert_eq!(
        rows[1].get("active_language_count"),
        Some(&Value::Integer(1))
    );

    languages
        .write(&mut environment, FieldValues::new().with("active", true))
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["active_language_count"])
        .await
        .unwrap();
    assert_eq!(
        rows[0].get("active_language_count"),
        Some(&Value::Integer(2)),
        "a field without store sees the other records as they are now"
    );
}

async fn stored_count(environment: &mut Environment, contact: &RecordSet) -> Option<Value> {
    contact
        .read(environment, &["language_count_at_save"])
        .await
        .unwrap()[0]
        .get("language_count_at_save")
        .cloned()
}

#[tokio::test]
async fn a_stored_compute_method_runs_at_create_and_when_a_dependency_changes() {
    let database = database("orm2_method_compute_stored").await;
    let mut environment = database.environment().await;
    let languages = languages(&mut environment, &[true]).await;
    let contact = environment
        .create("x.contact", vec![FieldValues::new().with("name", "Ann")])
        .await
        .unwrap();
    assert_eq!(
        stored_count(&mut environment, &contact).await,
        Some(Value::Integer(1))
    );

    languages
        .write(&mut environment, FieldValues::new().with("active", false))
        .await
        .unwrap();
    assert_eq!(
        stored_count(&mut environment, &contact).await,
        Some(Value::Integer(1)),
        "a stored field is recomputed only when its dependencies change"
    );
    contact
        .write(&mut environment, FieldValues::new().with("lang", "es"))
        .await
        .unwrap();
    assert_eq!(
        stored_count(&mut environment, &contact).await,
        Some(Value::Integer(0))
    );
}

#[tokio::test]
async fn a_compute_method_knows_the_record_it_computes() {
    let database = database("orm2_method_compute_record").await;
    let mut environment = database.environment().await;
    let contacts = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new().with("name", "Ann"),
                FieldValues::new().with("name", "Ann"),
                FieldValues::new().with("name", "Bob"),
            ],
        )
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["same_name_id"])
        .await
        .unwrap();
    let ids = contacts.ids();
    assert_eq!(rows[0].get("same_name_id"), Some(&Value::Integer(ids[1])));
    assert_eq!(rows[1].get("same_name_id"), Some(&Value::Integer(ids[0])));
    assert_eq!(rows[2].get("same_name_id"), Some(&Value::Null));

    let changes = environment
        .onchange(
            "x.contact",
            FieldValues::new().with("name", "Bob"),
            Some("name"),
        )
        .await
        .unwrap();
    assert_eq!(
        changes.get("same_name_id"),
        Some(&Value::Integer(ids[2])),
        "a form being edited sees the saved records"
    );
}

#[tokio::test]
async fn an_inverse_method_writes_through_other_records() {
    let database = database("orm2_method_inverse").await;
    let mut environment = database.environment().await;
    environment
        .create(
            "x.setting",
            vec![FieldValues::new().with("base_rate", Decimal::new(4, 0))],
        )
        .await
        .unwrap();
    let rates = environment
        .create(
            "x.rate",
            vec![FieldValues::new().with("company_rate", Decimal::new(5, 1))],
        )
        .await
        .unwrap();
    let rows = rates
        .read(&mut environment, &["rate", "company_rate"])
        .await
        .unwrap();
    assert_eq!(
        rows[0].get("rate"),
        Some(&Value::Decimal(Decimal::new(2, 0)))
    );
    assert_eq!(
        rows[0].get("company_rate"),
        Some(&Value::Decimal(Decimal::new(5, 1)))
    );

    rates
        .write(
            &mut environment,
            FieldValues::new().with("company_rate", Decimal::new(3, 0)),
        )
        .await
        .unwrap();
    let rows = rates.read(&mut environment, &["rate"]).await.unwrap();
    assert_eq!(
        rows[0].get("rate").and_then(Value::as_decimal),
        Some(Decimal::new(12, 0))
    );

    let changes = environment
        .onchange(
            "x.rate",
            FieldValues::new().with("company_rate", Decimal::new(1, 0)),
            Some("company_rate"),
        )
        .await
        .unwrap();
    assert_eq!(
        changes.get("rate").and_then(Value::as_decimal),
        Some(Decimal::new(4, 0))
    );
}

#[tokio::test]
async fn a_compute_method_can_be_overridden_by_another_module() {
    let database = TestDatabase::synchronized(
        "orm2_method_compute_override",
        &[&EnvironmentComputeModule, &PlusOneModule],
        &["plus_one"],
    )
    .await;
    let mut environment = database.environment().await;
    languages(&mut environment, &[true]).await;
    let contact = environment
        .create("x.contact", vec![FieldValues::new().with("name", "Ann")])
        .await
        .unwrap();
    let rows = contact
        .read(&mut environment, &["active_language_count"])
        .await
        .unwrap();
    assert_eq!(
        rows[0].get("active_language_count"),
        Some(&Value::Integer(2))
    );
}

#[tokio::test]
async fn a_compute_method_must_exist() {
    struct MissingMethodModule;

    impl Module for MissingMethodModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new(
                "missing_method",
                "1.0.0",
                "A compute method nobody declares",
            )
        }

        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(
                ModelDefinition::new("x.thing", "Thing")
                    .field(FieldDefinition::char("name"))
                    .field(
                        FieldDefinition::char("label")
                            .computed_by_method(&["name"], "compute_label"),
                    ),
            );
        }
    }

    let error = RegistryBuilder::build(&[&MissingMethodModule], &["missing_method".to_owned()])
        .err()
        .expect("the registry refuses a compute method that does not exist");
    assert!(error.to_string().contains("compute_label"));
}

#[tokio::test]
async fn onchange_methods_fill_other_fields_of_the_form() {
    let database = database("orm2_method_onchange").await;
    let mut environment = database.environment().await;
    languages(&mut environment, &[true]).await;
    let schema = environment.registry().model("x.contact").unwrap();
    assert!(schema.triggers_onchange("name"));
    assert!(!schema.triggers_onchange("lang"));
    let changed = environment
        .onchange(
            "x.contact",
            FieldValues::new().with("name", "Ann (es_PE)"),
            Some("name"),
        )
        .await
        .unwrap();
    assert_eq!(changed.get("lang"), Some(&Value::from("es_PE")));
    assert_eq!(
        changed.get("active_language_count"),
        Some(&Value::Integer(1)),
        "the fields computed from what the method gave follow"
    );
    let unchanged = environment
        .onchange(
            "x.contact",
            FieldValues::new().with("name", "Bob").with("lang", "en_US"),
            Some("name"),
        )
        .await
        .unwrap();
    assert!(!unchanged.contains("lang"));
    assert_eq!(
        environment
            .search_count("x.contact", &Domain::all())
            .await
            .unwrap(),
        0,
        "nothing is written"
    );
}

struct UnknownOnchangeModule;

impl Module for UnknownOnchangeModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("unknown_onchange", "1.0.0", "Names a missing method")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("x.note", "Note")
                .field(FieldDefinition::char("name"))
                .onchange(&["name"], "onchange_missing"),
        );
    }
}

#[test]
fn an_onchange_naming_a_missing_method_is_refused() {
    let error = RegistryBuilder::build(&[&UnknownOnchangeModule], &["unknown_onchange".to_owned()])
        .err()
        .expect("the registry refuses it");
    assert!(error.to_string().contains("onchange_missing"));
}
