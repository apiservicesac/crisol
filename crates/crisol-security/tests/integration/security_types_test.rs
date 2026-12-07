//! The security engine's building blocks, on their own.

use chrono::NaiveDate;
use crisol_orm::sql::{SqlFragment, SqlParameters};
use crisol_security::{DomainPlaceholders, PermissionSubject, PredicateAlgebra, SecurityError};
use serde_json::json;

fn predicate(sql: &str) -> SqlFragment {
    SqlFragment::new(sql.to_owned(), SqlParameters::new())
}

#[test]
fn predicates_fold_constants_and_treat_unknown_as_false() {
    let city = predicate("r0.\"city\" = 'Lima'");
    let (always, never) = (SqlFragment::constant(true), SqlFragment::constant(false));
    assert!(PredicateAlgebra::all(&[city.clone(), never.clone()]).is_false());
    assert!(PredicateAlgebra::any(&[city.clone(), always.clone()]).is_true());
    assert!(
        PredicateAlgebra::all(&[]).is_true(),
        "no restriction keeps everything"
    );
    assert!(
        PredicateAlgebra::any(&[]).is_false(),
        "no grant gives nothing"
    );
    assert!(PredicateAlgebra::not(&always).is_false());
    let negated = PredicateAlgebra::not(&city);
    assert!(
        negated.sql.starts_with("NOT COALESCE("),
        "a NULL comparison must not turn into a match: {}",
        negated.sql
    );
    let both = PredicateAlgebra::all(&[city.clone(), always, predicate("r0.\"active\"")]);
    assert_eq!(both.sql.matches("COALESCE").count(), 2, "{}", both.sql);
}

#[test]
fn placeholders_take_the_subject_s_values_and_refuse_unknown_ones() {
    let subject = PermissionSubject {
        user_id: 7,
        partner_id: None,
        company_id: 1,
        company_ids: vec![1, 3],
        group_ids: vec![2],
        language: "es_PE".to_owned(),
        today: NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(),
        generation: 0,
    };
    let domain = json!([
        "|",
        ["user_id", "=", "${user_id}"],
        ["company_id", "in", "${company_ids}"],
        ["partner_id", "=", "${partner_id}"],
        ["name", "=", "${user_id} literally"]
    ]);
    assert_eq!(
        DomainPlaceholders::substitute(&domain, &subject).unwrap(),
        json!([
            "|",
            ["user_id", "=", 7],
            ["company_id", "in", [1, 3]],
            ["partner_id", "=", false],
            ["name", "=", "${user_id} literally"]
        ])
    );
    assert!(matches!(
        DomainPlaceholders::substitute(&json!([["id", "=", "${password}"]]), &subject),
        Err(SecurityError::InvalidPermission(_))
    ));
}
