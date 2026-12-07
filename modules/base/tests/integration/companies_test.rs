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

    let branches = environment
        .create(
            "res.company",
            vec![
                FieldValues::new()
                    .with("name", "My Company (Lima)")
                    .with("street", "Av. Arequipa 123")
                    .with("vat", "20123456789")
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
