use crate::support::{SalesModule, TestDatabase};
use crisol_core::FieldValues;
use crisol_orm::OrmError;

#[tokio::test]
async fn company_rule_applies_to_read_write_and_unlink_by_id() {
    let database = TestDatabase::synchronized("access", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let companies = environment
        .create(
            "test.company",
            vec![
                FieldValues::new().with("name", "One"),
                FieldValues::new().with("name", "Two"),
            ],
        )
        .await
        .unwrap();
    let (one, two) = (companies.ids()[0], companies.ids()[1]);
    let partners = environment
        .create(
            "test.partner",
            vec![
                FieldValues::new()
                    .with("name", "Mine")
                    .with("company_id", one),
                FieldValues::new()
                    .with("name", "Theirs")
                    .with("company_id", two),
                FieldValues::new().with("name", "Shared"),
            ],
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();
    let (mine, theirs, shared) = (partners.ids()[0], partners.ids()[1], partners.ids()[2]);

    let mut scoped = database
        .environment()
        .await
        .with_context(|context| context.with_companies(vec![one]));
    let allowed = scoped.browse("test.partner", vec![mine, shared]);
    assert_eq!(allowed.read(&mut scoped, &["name"]).await.unwrap().len(), 2);
    allowed
        .write(&mut scoped, FieldValues::new().with("city", "Lima"))
        .await
        .unwrap();

    let forbidden = scoped.browse("test.partner", vec![mine, theirs]);
    let denied = forbidden.read(&mut scoped, &["name"]).await.unwrap_err();
    assert!(
        matches!(denied, OrmError::AccessDenied { ref ids, .. } if ids == &vec![theirs]),
        "{denied}"
    );
    assert!(matches!(
        forbidden
            .write(&mut scoped, FieldValues::new().with("city", "Cusco"))
            .await,
        Err(OrmError::AccessDenied { .. })
    ));
    assert!(matches!(
        forbidden.unlink(&mut scoped).await,
        Err(OrmError::AccessDenied { .. })
    ));
}
