use crisol_core::FieldValues;
use crisol_testkit::{QueryBudget, TestDatabase};

/// Contacts each budget is checked with.
const RECORDS: usize = 100;

#[tokio::test]
async fn creating_contacts_is_set_based() {
    let database = TestDatabase::with_base("base_budget_create").await;
    let mut environment = database.environment().await;
    let company = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Holding")
                    .with("is_company", true),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let contacts: Vec<FieldValues> = (0..RECORDS)
        .map(|index| {
            let contact = FieldValues::new().with("name", format!("Contact {index:03}"));
            if index % 2 == 0 {
                contact.with("parent_id", company)
            } else {
                contact
            }
        })
        .collect();
    let before = environment.query_count();
    environment.create("res.partner", contacts).await.unwrap();
    QueryBudget::constant(8).assert_within(
        "create contacts",
        RECORDS as u64,
        environment.query_count() - before,
    );
}
