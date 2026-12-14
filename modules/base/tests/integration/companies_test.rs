use crisol_core::{Domain, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_orm::SearchOptions;
use crisol_testkit::TestDatabase;

#[tokio::test]
async fn companies_are_contacts_with_branches_and_bank_accounts() {
    let database = TestDatabase::with_modules("base_companies", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let main = environment
        .search(
            "res.company",
            &Domain::all(),
            &SearchOptions::new().limit(1),
        )
        .await
        .unwrap();
    let main_values = &main
        .read(&mut environment, &["name", "is_company", "partner_id"])
        .await
        .unwrap()[0];
    assert_eq!(main_values.get("name"), Some(&Value::from("My Company")));
    assert_eq!(main_values.get("is_company"), Some(&Value::Boolean(true)));

    main.write(
        &mut environment,
        FieldValues::new().with("vat", "20123456789"),
    )
    .await
    .unwrap();
    let branches = environment
        .create(
            "res.company",
            vec![
                FieldValues::new()
                    .with("name", "My Company (Lima)")
                    .with("street", "Av. Arequipa 123")
                    .with("parent_id", main.ids()[0]),
            ],
        )
        .await
        .unwrap();
    let branch = &branches
        .read(
            &mut environment,
            &["partner_id", "parent_path", "layout_background"],
        )
        .await
        .unwrap()[0];
    assert_eq!(branch.get("layout_background"), Some(&Value::from("Blank")));
    let partner_id = branch
        .get("partner_id")
        .and_then(Value::as_integer)
        .unwrap();
    let partner = &environment
        .browse("res.partner", vec![partner_id])
        .read(&mut environment, &["name", "street", "vat"])
        .await
        .unwrap()[0];
    assert_eq!(partner.get("name"), Some(&Value::from("My Company (Lima)")));
    assert_eq!(
        partner.get("street"),
        Some(&Value::from("Av. Arequipa 123"))
    );
    assert_eq!(partner.get("vat"), Some(&Value::from("20123456789")));
    assert_eq!(
        branch.get("parent_path"),
        Some(&Value::from(format!(
            "{}/{}/",
            main.ids()[0],
            branches.ids()[0]
        )))
    );

    environment
        .create(
            "res.partner.bank",
            vec![
                FieldValues::new()
                    .with("acc_number", "191-1234567-0-12")
                    .with("partner_id", partner_id),
            ],
        )
        .await
        .unwrap();
    let accounts = branches
        .read(&mut environment, &["bank_ids"])
        .await
        .unwrap();
    assert!(
        matches!(accounts[0].get("bank_ids"), Some(Value::Ids(ids)) if ids.len() == 1),
        "the company's bank accounts are its contact's"
    );
}

#[tokio::test]
async fn branches_share_the_tax_data_and_layout_of_their_root_company() {
    let database = TestDatabase::with_modules("base_branch_shared_data", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let root = environment
        .create(
            "res.company",
            vec![
                FieldValues::new()
                    .with("name", "Andes Trading S.A.C.")
                    .with("vat", "20512345678")
                    .with("primary_color", "#1f6f5c"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let branch = environment
        .create(
            "res.company",
            vec![
                FieldValues::new()
                    .with("name", "Andes Trading — Trujillo")
                    .with("parent_id", root),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let shared = |rows: Vec<FieldValues>, field: &str| rows[0].get(field).cloned();
    let rows = environment
        .browse("res.company", vec![branch])
        .read(&mut environment, &["vat", "primary_color"])
        .await
        .unwrap();
    assert_eq!(
        shared(rows.clone(), "vat"),
        Some(Value::from("20512345678"))
    );
    assert_eq!(shared(rows, "primary_color"), Some(Value::from("#1f6f5c")));

    environment
        .browse("res.company", vec![root])
        .write(
            &mut environment,
            FieldValues::new().with("vat", "20598765432"),
        )
        .await
        .unwrap();
    environment
        .browse("res.company", vec![branch])
        .write(
            &mut environment,
            FieldValues::new().with("primary_color", "#000000"),
        )
        .await
        .unwrap();
    let rows = environment
        .browse("res.company", vec![branch])
        .read(&mut environment, &["vat", "primary_color"])
        .await
        .unwrap();
    assert_eq!(
        shared(rows.clone(), "vat"),
        Some(Value::from("20598765432"))
    );
    assert_eq!(
        shared(rows, "primary_color"),
        Some(Value::from("#1f6f5c")),
        "a branch keeps the layout of its root company"
    );
}
