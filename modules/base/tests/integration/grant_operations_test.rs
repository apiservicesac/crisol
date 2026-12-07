use crisol_core::{FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_testkit::TestDatabase;

fn operations(rows: &[FieldValues]) -> Vec<String> {
    rows.iter()
        .map(|row| {
            row.get("operations")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

#[tokio::test]
async fn operation_checkboxes_read_and_write_the_operations_of_each_permission() {
    let database = TestDatabase::with_modules("base_grant_operations", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let grants = environment
        .create(
            "crisol.grant",
            vec![
                FieldValues::new()
                    .with("name", "Partners read")
                    .with("model", "res.partner")
                    .with("operations", "read"),
                FieldValues::new()
                    .with("name", "Partners write")
                    .with("model", "res.partner")
                    .with("operations", "write,archive"),
                FieldValues::new()
                    .with("name", "Partners everything")
                    .with("model", "res.partner")
                    .with("operations", "*"),
            ],
        )
        .await
        .unwrap();
    let rows = grants
        .read(&mut environment, &["perm_read", "perm_write", "perm_print"])
        .await
        .unwrap();
    let flags: Vec<(Option<&Value>, Option<&Value>, Option<&Value>)> = rows
        .iter()
        .map(|row| {
            (
                row.get("perm_read"),
                row.get("perm_write"),
                row.get("perm_print"),
            )
        })
        .collect();
    let yes = Some(&Value::Boolean(true));
    let no = Some(&Value::Boolean(false));
    assert_eq!(flags, [(yes, no, no), (no, yes, no), (yes, yes, yes)]);

    environment
        .browse("crisol.grant", grants.ids()[..2].to_vec())
        .write(
            &mut environment,
            FieldValues::new().with("perm_create", true),
        )
        .await
        .unwrap();
    let rows = grants
        .read(&mut environment, &["operations"])
        .await
        .unwrap();
    assert_eq!(
        operations(&rows),
        ["read,create", "create,write,archive", "*"],
        "checking a box keeps each permission's other operations"
    );

    environment
        .browse("crisol.grant", vec![grants.ids()[2]])
        .write(
            &mut environment,
            FieldValues::new().with("perm_unlink", false),
        )
        .await
        .unwrap();
    let rows = grants
        .read(&mut environment, &["operations"])
        .await
        .unwrap();
    assert_eq!(
        operations(&rows)[2],
        "read,create,write,archive,export,import,print",
        "unchecking one operation of * lists the others"
    );
}
