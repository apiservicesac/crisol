use crisol_core::{Domain, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_orm::sql::SqlStatement;
use crisol_orm::{Environment, SchemaSynchronizer, SearchOptions};
use crisol_testkit::TestDatabase;
use serde_json::json;
use sqlx::Row;

async fn country(environment: &mut Environment, code: &str) -> i64 {
    let domain = Domain::equal("code", json!(code));
    environment
        .search("res.country", &domain, &SearchOptions::new())
        .await
        .unwrap()
        .ids()[0]
}

async fn create(environment: &mut Environment, values: FieldValues) -> i64 {
    environment
        .create("res.partner", vec![values])
        .await
        .unwrap()
        .ids()[0]
}

async fn names(environment: &mut Environment, ids: &[i64]) -> Vec<(Value, Value, Value)> {
    environment
        .browse("res.partner", ids.to_vec())
        .read(
            environment,
            &[
                "complete_name",
                "commercial_partner_id",
                "commercial_company_name",
            ],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| {
            (
                row.get("complete_name").cloned().unwrap(),
                row.get("commercial_partner_id").cloned().unwrap(),
                row.get("commercial_company_name").cloned().unwrap(),
            )
        })
        .collect()
}

#[tokio::test]
async fn people_of_a_company_show_its_name_and_follow_it() {
    let database = TestDatabase::with_modules("base_contacts", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let acme = create(
        &mut environment,
        FieldValues::new()
            .with("name", "Acme")
            .with("is_company", true),
    )
    .await;
    let john = create(
        &mut environment,
        FieldValues::new()
            .with("name", "John")
            .with("parent_id", acme),
    )
    .await;
    let invoicing = create(
        &mut environment,
        FieldValues::new()
            .with("parent_id", john)
            .with("type", "invoice"),
    )
    .await;
    let freelancer = create(
        &mut environment,
        FieldValues::new()
            .with("name", "Ana")
            .with("company_name", "Ana Consulting"),
    )
    .await;
    assert_eq!(
        names(&mut environment, &[acme, john, invoicing, freelancer]).await,
        [
            (
                Value::from("Acme"),
                Value::Integer(acme),
                Value::from("Acme")
            ),
            (
                Value::from("Acme, John"),
                Value::Integer(acme),
                Value::from("Acme")
            ),
            (
                Value::from("Acme, Invoice"),
                Value::Integer(acme),
                Value::from("Acme")
            ),
            (
                Value::from("Ana Consulting, Ana"),
                Value::Integer(freelancer),
                Value::from("Ana Consulting")
            ),
        ]
    );
    let display = environment
        .display_names("res.partner", &[john])
        .await
        .unwrap();
    assert_eq!(display.get(&john).map(String::as_str), Some("Acme, John"));

    environment
        .browse("res.partner", vec![acme])
        .write(
            &mut environment,
            FieldValues::new().with("name", "Acme Corp"),
        )
        .await
        .unwrap();
    assert_eq!(
        names(&mut environment, &[john, invoicing]).await,
        [
            (
                Value::from("Acme Corp, John"),
                Value::Integer(acme),
                Value::from("Acme Corp")
            ),
            (
                Value::from("Acme Corp, Invoice"),
                Value::Integer(acme),
                Value::from("Acme Corp")
            ),
        ],
        "renaming the company renames its whole hierarchy"
    );

    environment
        .browse("res.partner", vec![john])
        .write(
            &mut environment,
            FieldValues::new().with("parent_id", Value::Null),
        )
        .await
        .unwrap();
    assert_eq!(
        names(&mut environment, &[john, invoicing]).await,
        [
            (Value::from("John"), Value::Integer(john), Value::Null),
            (
                Value::from("John, Invoice"),
                Value::Integer(john),
                Value::Null
            ),
        ],
        "a person leaving the company becomes their own commercial entity"
    );

    let nameless = environment
        .create(
            "res.partner",
            vec![FieldValues::new().with("email", "x@example.com")],
        )
        .await;
    assert!(nameless.is_err(), "contacts require a name");
}

#[tokio::test]
async fn addresses_follow_the_country_format_and_accounts_are_sanitized() {
    let database = TestDatabase::with_modules("base_addresses", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let united_states = country(&mut environment, "US").await;
    let state = environment
        .search(
            "res.country.state",
            &Domain::equal("country_id", json!(united_states))
                .and(Domain::equal("code", json!("NY"))),
            &SearchOptions::new(),
        )
        .await
        .unwrap()
        .ids()[0];
    let acme = create(
        &mut environment,
        FieldValues::new()
            .with("name", "Acme")
            .with("is_company", true)
            .with("street", "5 Main Street")
            .with("city", "Albany")
            .with("zip", "12207")
            .with("state_id", state)
            .with("country_id", united_states),
    )
    .await;
    let addresses = environment
        .browse("res.partner", vec![acme])
        .call(&mut environment, "display_address", json!({}))
        .await
        .unwrap();
    assert_eq!(
        addresses[acme.to_string()],
        json!("Acme\n5 Main Street\nAlbany NY 12207\nUnited States")
    );

    let account = environment
        .create(
            "res.partner.bank",
            vec![
                FieldValues::new()
                    .with("acc_number", "pe-123 456.789")
                    .with("partner_id", acme),
            ],
        )
        .await
        .unwrap();
    let rows = account
        .read(&mut environment, &["sanitized_acc_number"])
        .await
        .unwrap();
    assert_eq!(
        rows[0].get("sanitized_acc_number"),
        Some(&Value::from("PE123456789"))
    );
    account
        .write(
            &mut environment,
            FieldValues::new()
                .with("street", "Av. Argentina 2345")
                .with("city", "Lima"),
        )
        .await
        .unwrap();
    let details = account
        .read(&mut environment, &["account_type", "street", "city"])
        .await
        .unwrap();
    assert_eq!(details[0].get("account_type"), Some(&Value::from("bank")));
    assert_eq!(
        details[0].get("street"),
        Some(&Value::from("Av. Argentina 2345"))
    );
    let duplicate = environment
        .create(
            "res.partner.bank",
            vec![
                FieldValues::new()
                    .with("acc_number", "PE 123456789")
                    .with("partner_id", acme),
            ],
        )
        .await;
    assert!(duplicate.is_err(), "an account number is unique per holder");
}

#[tokio::test]
async fn company_type_is_computed_from_is_company_and_written_back() {
    let database = TestDatabase::with_modules("base_company_type", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let acme = create(
        &mut environment,
        FieldValues::new()
            .with("name", "Acme")
            .with("company_type", "company"),
    )
    .await;
    let ann = create(&mut environment, FieldValues::new().with("name", "Ann")).await;
    let read = |rows: Vec<FieldValues>| -> Vec<(Value, Value)> {
        rows.into_iter()
            .map(|row| {
                (
                    row.get("company_type").cloned().unwrap_or(Value::Null),
                    row.get("is_company").cloned().unwrap_or(Value::Null),
                )
            })
            .collect()
    };
    let partners = environment.browse("res.partner", vec![acme, ann]);
    let rows = partners
        .read(&mut environment, &["company_type", "is_company"])
        .await
        .unwrap();
    assert_eq!(
        read(rows),
        [
            (Value::from("company"), Value::Boolean(true)),
            (Value::from("person"), Value::Boolean(false))
        ]
    );
    environment
        .browse("res.partner", vec![ann])
        .write(
            &mut environment,
            FieldValues::new().with("company_type", "company"),
        )
        .await
        .unwrap();
    let rows = partners
        .read(&mut environment, &["company_type", "is_company"])
        .await
        .unwrap();
    assert_eq!(
        read(rows)[1],
        (Value::from("company"), Value::Boolean(true))
    );
    let changed = environment
        .onchange(
            "res.partner",
            FieldValues::new()
                .with("is_company", true)
                .with("company_type", "person"),
            Some("company_type"),
        )
        .await
        .unwrap();
    assert_eq!(changed.get("is_company"), Some(&Value::Boolean(false)));
}

#[tokio::test]
async fn languages_and_timezones_are_selections_and_contacts_take_their_company_language() {
    let database = TestDatabase::with_modules("base_partner_language", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let spanish = Domain::equal("code", json!("es_PE"));
    environment
        .search(
            "res.lang",
            &spanish,
            &SearchOptions::new().include_archived(),
        )
        .await
        .unwrap()
        .write(&mut environment, FieldValues::new().with("active", true))
        .await
        .unwrap();
    let mut resolver = crisol_orm::SelectionResolver::new();
    let languages = resolver
        .options(&mut environment, "res.users", "lang")
        .await
        .unwrap();
    let codes: Vec<&str> = languages
        .iter()
        .map(|option| option.value.as_str())
        .collect();
    assert_eq!(codes, ["en_US", "es_PE"], "active languages, by name");
    let timezones = resolver
        .options(&mut environment, "res.partner", "tz")
        .await
        .unwrap();
    assert!(
        timezones
            .iter()
            .any(|option| option.value == "America/Lima")
    );
    assert!(
        timezones
            .last()
            .is_some_and(|option| option.value.starts_with("Etc/"))
    );

    let acme = create(
        &mut environment,
        FieldValues::new()
            .with("name", "Acme")
            .with("is_company", true)
            .with("lang", "es_PE"),
    )
    .await;
    let ann = create(
        &mut environment,
        FieldValues::new()
            .with("name", "Ann")
            .with("parent_id", acme),
    )
    .await;
    let bob = create(&mut environment, FieldValues::new().with("name", "Bob")).await;
    let rows = environment
        .browse("res.partner", vec![ann, bob])
        .read(&mut environment, &["lang", "tz"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("lang"), Some(&Value::from("es_PE")));
    assert_eq!(
        rows[1].get("lang"),
        Some(&Value::from("en_US")),
        "the creating user's language"
    );
    assert!(
        environment
            .browse("res.partner", vec![bob])
            .write(
                &mut environment,
                FieldValues::new().with("tz", "Mars/Olympus")
            )
            .await
            .is_err()
    );
    assert!(
        environment
            .browse("res.partner", vec![bob])
            .write(&mut environment, FieldValues::new().with("lang", "fr_FR"))
            .await
            .is_err(),
        "an inactive language is refused"
    );
}

async fn read_one(environment: &mut Environment, id: i64, field_name: &str) -> Value {
    environment
        .browse("res.partner", vec![id])
        .read(environment, &[field_name])
        .await
        .unwrap()[0]
        .get(field_name)
        .cloned()
        .unwrap()
}

#[tokio::test]
async fn contacts_count_the_active_languages_and_know_their_timezone_offset() {
    let database = TestDatabase::with_modules("base_contacts_languages", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let ann = create(
        &mut environment,
        FieldValues::new()
            .with("name", "Ann")
            .with("tz", "Asia/Kolkata"),
    )
    .await;
    let bob = create(&mut environment, FieldValues::new().with("name", "Bob")).await;
    assert_eq!(
        read_one(&mut environment, ann, "active_lang_count").await,
        Value::Integer(1)
    );
    let spanish = Domain::equal("code", json!("es_PE"));
    let peru = environment
        .search(
            "res.lang",
            &spanish,
            &SearchOptions::new().include_archived(),
        )
        .await
        .unwrap();
    peru.write(&mut environment, FieldValues::new().with("active", true))
        .await
        .unwrap();
    assert_eq!(
        read_one(&mut environment, ann, "active_lang_count").await,
        Value::Integer(2)
    );
    assert_eq!(
        read_one(&mut environment, ann, "tz_offset").await,
        Value::from("+0530")
    );
    assert_eq!(
        read_one(&mut environment, bob, "tz_offset").await,
        Value::from("+0000"),
        "without a timezone, UTC"
    );
}

#[tokio::test]
async fn contacts_with_the_same_tax_id_are_flagged_as_duplicates() {
    let database = TestDatabase::with_modules("base_contacts_same_vat", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let peru = country(&mut environment, "PE").await;
    let acme = create(
        &mut environment,
        FieldValues::new()
            .with("name", "Acme")
            .with("is_company", true)
            .with("vat", "20100047218")
            .with("country_id", peru)
            .with("company_registry", "R-1"),
    )
    .await;
    let john = create(
        &mut environment,
        FieldValues::new()
            .with("name", "John")
            .with("parent_id", acme)
            .with("vat", "20100047218"),
    )
    .await;
    let archived_copy = create(
        &mut environment,
        FieldValues::new()
            .with("name", "Acme old")
            .with("is_company", true)
            .with("vat", "20100047218")
            .with("active", false),
    )
    .await;
    assert_eq!(
        read_one(&mut environment, acme, "same_vat_partner_id").await,
        Value::Integer(archived_copy),
        "archived contacts count, the contact's own people do not"
    );
    assert_eq!(
        read_one(&mut environment, john, "same_vat_partner_id").await,
        Value::Null,
        "people of a company are not checked"
    );
    assert_eq!(
        read_one(&mut environment, acme, "same_company_registry_partner_id").await,
        Value::Null
    );

    let changes = environment
        .onchange(
            "res.partner",
            FieldValues::new()
                .with("name", "New")
                .with("country_id", peru)
                .with("company_registry", "R-1")
                .with("vat", "/"),
            Some("company_registry"),
        )
        .await
        .unwrap();
    assert_eq!(
        changes.get("same_company_registry_partner_id"),
        Some(&Value::Integer(acme))
    );
    assert_eq!(
        changes.get("same_vat_partner_id"),
        None,
        "`/` marks a contact without tax ID"
    );
}

#[tokio::test]
async fn the_contact_list_is_ordered_from_an_index_and_searched_by_trigrams() {
    let database = TestDatabase::with_modules("base_contacts_indexes", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let rows = environment
        .fetch_all(SqlStatement::without_parameters(
            "SELECT indexname::text FROM pg_indexes WHERE tablename = 'res_partner' \
             AND indexname LIKE 'res_partner__complete_name_%' ORDER BY indexname"
                .to_owned(),
        ))
        .await
        .unwrap();
    let names: Vec<String> = rows.iter().map(|row| row.get(0)).collect();
    assert_eq!(
        names,
        [
            "res_partner__complete_name_index",
            "res_partner__complete_name_trigram"
        ]
    );
    let report = SchemaSynchronizer::synchronize(&mut environment)
        .await
        .unwrap();
    assert!(
        !report
            .unindexed_orders
            .contains(&"res.partner.complete_name".to_owned()),
        "{:?}",
        report.unindexed_orders
    );
}

#[tokio::test]
async fn contacts_keep_a_unique_barcode_and_valid_additional_identifiers() {
    let database = TestDatabase::with_modules("base_partner_identifiers", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let andina = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Andina Textiles")
                    .with("barcode", "7750123000014")
                    .with(
                        "additional_identifiers",
                        Value::Json(json!({ "GLN": "7750123000014", "DUNS": "91-234-5678", "LEI": "5493001KJTIIGC8Y1R12" })),
                    ),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let duplicate = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Copy")
                    .with("barcode", "7750123000014"),
            ],
        )
        .await;
    assert!(duplicate.is_err(), "barcodes are unique");
    for wrong in [
        json!({ "GLN": "7750123000018" }),
        json!({ "DUNS": "1234" }),
        json!({ "LEI": "5493001KJTIIGC8Y1R13" }),
        json!({ "VAT": "x" }),
    ] {
        let refused = environment
            .browse("res.partner", vec![andina])
            .write(
                &mut environment,
                FieldValues::new().with("additional_identifiers", Value::Json(wrong.clone())),
            )
            .await;
        assert!(refused.is_err(), "{wrong} is refused");
    }
    let types = environment
        .browse("res.partner", Vec::new())
        .call(&mut environment, "additional_identifier_types", json!({}))
        .await
        .unwrap();
    let keys: Vec<&str> = types
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|kind| kind["key"].as_str())
        .collect();
    assert_eq!(keys, ["GLN", "DUNS", "LEI", "OTHER"]);
}

#[tokio::test]
async fn merging_contacts_moves_what_points_at_them_and_archives_them() {
    let database = TestDatabase::with_modules("base_partner_merge", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let tag = environment
        .create(
            "res.partner.category",
            vec![FieldValues::new().with("name", "Textiles")],
        )
        .await
        .unwrap()
        .ids()[0];
    let partners = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Andina Textiles S.A.C.")
                    .with("is_company", true),
                FieldValues::new()
                    .with("name", "Andina Textiles SAC")
                    .with("email", "andina@example.com")
                    .with("category_id", Value::Ids(vec![tag])),
                FieldValues::new()
                    .with("name", "ANDINA TEXTILES")
                    .with("city", "Arequipa"),
            ],
        )
        .await
        .unwrap()
        .ids()
        .to_vec();
    let (destination, second, third) = (partners[0], partners[1], partners[2]);
    let child = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "María Quispe")
                    .with("parent_id", second),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let account = environment
        .create(
            "res.partner.bank",
            vec![
                FieldValues::new()
                    .with("acc_number", "193-1234567")
                    .with("partner_id", third),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let wizard = environment
        .create(
            "base.partner.merge.automatic.wizard",
            vec![
                FieldValues::new()
                    .with("partner_ids", Value::Ids(partners.clone()))
                    .with("dst_partner_id", destination),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let counts = environment
        .browse("base.partner.merge.automatic.wizard", Vec::new())
        .call(
            &mut environment,
            "partner_reference_counts",
            json!({ "partner_ids": partners }),
        )
        .await
        .unwrap();
    assert!(
        counts[second.to_string()].as_i64().unwrap() >= 1,
        "{counts}"
    );
    environment
        .browse("base.partner.merge.automatic.wizard", vec![wizard])
        .call(&mut environment, "action_merge", json!({}))
        .await
        .unwrap();
    assert_eq!(
        field_of(&mut environment, "res.partner", child, "parent_id")
            .await
            .and_then(|v| v.as_integer()),
        Some(destination)
    );
    assert_eq!(
        field_of(&mut environment, "res.partner.bank", account, "partner_id")
            .await
            .and_then(|v| v.as_integer()),
        Some(destination)
    );
    assert_eq!(
        field_of(&mut environment, "res.partner", destination, "category_id").await,
        Some(Value::Ids(vec![tag]))
    );
    assert_eq!(
        field_of(&mut environment, "res.partner", destination, "email").await,
        Some(Value::from("andina@example.com"))
    );
    assert_eq!(
        field_of(&mut environment, "res.partner", destination, "city").await,
        Some(Value::from("Arequipa"))
    );
    let archived = environment
        .search_count(
            "res.partner",
            &Domain::is_in("id", json!([second, third])).and(Domain::equal("active", json!(false))),
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(archived, 2);

    let refused = environment
        .create(
            "base.partner.merge.automatic.wizard",
            vec![
                FieldValues::new()
                    .with("partner_ids", Value::Ids(vec![destination, child]))
                    .with("dst_partner_id", child),
            ],
        )
        .await
        .unwrap();
    assert!(
        refused
            .call(&mut environment, "action_merge", json!({}))
            .await
            .is_err(),
        "a contact is not merged into its own child"
    );
}

async fn field_of(
    environment: &mut Environment,
    model: &str,
    id: i64,
    field: &str,
) -> Option<Value> {
    environment
        .browse(model, vec![id])
        .read(environment, &[field])
        .await
        .unwrap()[0]
        .get(field)
        .cloned()
}
