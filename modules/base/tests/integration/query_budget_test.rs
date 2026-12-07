use crisol_core::{FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_orm::Environment;
use crisol_orm::sql::SqlStatement;
use crisol_testkit::{QueryBudget, TestDatabase};
use sqlx::Row;

/// Contacts each budget is checked with.
const RECORDS: usize = 100;

#[tokio::test]
async fn creating_contacts_is_set_based() {
    let database = TestDatabase::with_modules("base_budget_create", &[&BaseModule]).await;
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
    let updated_before = updated_partners(&mut environment).await;
    let before = environment.query_count();
    let created = environment.create("res.partner", contacts).await.unwrap();
    let queries = environment.query_count() - before;
    // 2 of them write the audit log entry of the creation.
    QueryBudget::constant(9).assert_within("create contacts", RECORDS as u64, queries);
    assert_eq!(
        updated_partners(&mut environment).await,
        updated_before,
        "new contacts are written once, their computed fields with them"
    );
    let rows = created
        .read(
            &mut environment,
            &["complete_name", "commercial_partner_id", "parent_name"],
        )
        .await
        .unwrap();
    assert_eq!(
        rows[0].get("complete_name"),
        Some(&Value::from("Holding, Contact 000"))
    );
    assert_eq!(
        rows[0].get("commercial_partner_id"),
        Some(&Value::Integer(company))
    );
    assert_eq!(rows[0].get("parent_name"), Some(&Value::from("Holding")));
    assert_eq!(
        rows[1].get("complete_name"),
        Some(&Value::from("Contact 001"))
    );
    assert_eq!(
        rows[1].get("commercial_partner_id"),
        Some(&Value::Integer(created.ids()[1]))
    );
}

/// Rows of `res_partner` updated so far by the transaction.
async fn updated_partners(environment: &mut Environment) -> i64 {
    let rows = environment
        .fetch_all(SqlStatement::without_parameters(
            "SELECT pg_stat_get_xact_tuples_updated('res_partner'::regclass)".to_owned(),
        ))
        .await
        .unwrap();
    rows[0].get(0)
}
