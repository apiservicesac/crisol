use std::collections::HashSet;

use crisol_core::{CrisolError, Domain, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_base::models::WindowAction;
use crisol_module_l10n_pe::PeruLocalizationModule;
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_testkit::TestDatabase;

/// Every shipped module installed; the database lives as long as the first value.
async fn installed_environment(name: &str) -> (TestDatabase, Environment) {
    let database = TestDatabase::installed_from_template(
        "l10n_pe",
        name,
        &[&BaseModule, &PeruLocalizationModule],
        &["l10n_pe"],
    )
    .await;
    let environment = database.environment().await;
    (database, environment)
}

fn action(path: Option<&str>) -> FieldValues {
    let values = FieldValues::new()
        .with("name", "Partners")
        .with("res_model", "res.partner");
    match path {
        Some(path) => values.with("path", path),
        None => values,
    }
}

fn validation_message(error: OrmError) -> String {
    match error {
        OrmError::Core(CrisolError::Validation(message)) => message,
        other => panic!("expected a validation error, got {other:?}"),
    }
}

#[tokio::test]
async fn every_shipped_action_has_a_valid_unique_path() {
    let (_database, mut environment) = installed_environment("action_paths_shipped").await;
    let actions = environment
        .search_read(
            "ir.actions.act_window",
            &Domain::all(),
            &["name", "path"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert!(!actions.is_empty());
    let mut paths = HashSet::new();
    for action in &actions {
        let path = action
            .get("path")
            .and_then(Value::as_text)
            .unwrap_or_else(|| panic!("{action:?} has no path"));
        assert!(
            !path.starts_with("action-") && !path.starts_with("m-") && path != "new",
            "{path}"
        );
        assert!(paths.insert(path.to_owned()), "`{path}` is repeated");
    }
    for expected in ["contacts", "companies", "users", "sequences", "apps"] {
        assert!(paths.contains(expected), "{expected}");
    }
}

#[tokio::test]
async fn paths_follow_odoo_rules() {
    let (_database, mut environment) = installed_environment("action_paths_rules").await;
    let accepted = environment
        .create(
            "ir.actions.act_window",
            vec![action(Some("partner-cards_2"))],
        )
        .await;
    assert!(accepted.is_ok(), "{accepted:?}");
    let rejected = [
        ("Partners", WindowAction::INVALID_PATH),
        ("2partners", WindowAction::INVALID_PATH),
        ("partners.all", WindowAction::INVALID_PATH),
        ("m-partners", WindowAction::RESERVED_MODEL_PREFIX),
        ("action-partners", WindowAction::RESERVED_ACTION_PREFIX),
        ("new", WindowAction::RESERVED_NEW),
    ];
    for (path, term) in rejected {
        let error = environment
            .create("ir.actions.act_window", vec![action(Some(path))])
            .await
            .unwrap_err();
        assert_eq!(validation_message(error), term.source, "{path}");
    }
    let missing = environment
        .create("ir.actions.act_window", vec![action(None)])
        .await
        .unwrap_err();
    assert!(validation_message(missing).contains("path"));
    let duplicate = environment
        .create("ir.actions.act_window", vec![action(Some("contacts"))])
        .await
        .unwrap_err();
    assert!(
        matches!(duplicate, OrmError::Database(_)),
        "the unique index refuses a second `contacts`: {duplicate:?}"
    );
}
