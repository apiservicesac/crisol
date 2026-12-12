use crisol_core::{ExternalIdentifier, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_base::services::GroupImplication;
use crisol_testkit::TestDatabase;

async fn new_user_groups(environment: &mut crisol_orm::Environment, login: &str) -> Vec<i64> {
    let user = environment
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("name", login)
                    .with("login", login)
                    .with("company_id", 1),
            ],
        )
        .await
        .unwrap();
    match user
        .read(environment, &["group_ids"])
        .await
        .unwrap()
        .remove(0)
        .get("group_ids")
    {
        Some(Value::Ids(ids)) => ids.clone(),
        other => panic!("group ids: {other:?}"),
    }
}

#[tokio::test]
async fn new_users_get_internal_user_and_the_default_access_rights() {
    let database = TestDatabase::with_modules("base_new_user_groups", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let internal = environment
        .reference(&ExternalIdentifier::from_static("base.group_user"))
        .await
        .unwrap();
    let default_group = environment
        .reference(&ExternalIdentifier::from_static("base.default_user_group"))
        .await
        .unwrap();
    let export = environment
        .reference(&ExternalIdentifier::from_static("base.group_allow_export"))
        .await
        .unwrap();
    assert_eq!(new_user_groups(&mut environment, "ana").await, [internal]);

    GroupImplication::apply(&mut environment, &[default_group], export)
        .await
        .unwrap();
    let mut expected = vec![internal, export];
    expected.sort_unstable();
    assert_eq!(new_user_groups(&mut environment, "luis").await, expected);
}
