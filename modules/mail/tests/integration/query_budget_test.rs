use crisol_core::FieldValues;
use crisol_testkit::QueryBudget;

use crate::support::MailFixture;

/// Records each budget is checked with: enough for a statement per record
/// to blow any constant budget.
const RECORDS: usize = 100;

fn contacts(prefix: &str) -> Vec<FieldValues> {
    (0..RECORDS)
        .map(|index| {
            FieldValues::new()
                .with("name", format!("{prefix} {index:03}"))
                .with("email", format!("{prefix}{index}@example.com"))
        })
        .collect()
}

#[tokio::test]
async fn creating_contacts_with_chatter_is_set_based() {
    let fixture = MailFixture::create("mail_budget_create").await;
    let mut admin = fixture.superuser().await;
    let (ana, _) = fixture.user(&mut admin, "ana", "email").await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let before = environment.query_count();
    environment
        .create("res.partner", contacts("Contact"))
        .await
        .unwrap();
    // 2 of them write the audit log entry of the creation.
    QueryBudget::constant(27).assert_within(
        "create with mail",
        RECORDS as u64,
        environment.query_count() - before,
    );
}

#[tokio::test]
async fn writing_tracked_fields_is_set_based() {
    let fixture = MailFixture::create("mail_budget_write").await;
    let mut admin = fixture.superuser().await;
    let (ana, _) = fixture.user(&mut admin, "ana", "email").await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let created = environment
        .create("res.partner", contacts("Contact"))
        .await
        .unwrap();
    let before = environment.query_count();
    created
        .write(
            &mut environment,
            FieldValues::new()
                .with("email", "changed@example.com")
                .with("phone", "+51 999 000 111"),
        )
        .await
        .unwrap();
    // 2 of them write the audit log entries of the change.
    QueryBudget::constant(22).assert_within(
        "tracked write",
        RECORDS as u64,
        environment.query_count() - before,
    );
}
