use std::sync::Arc;

use chrono::NaiveDate;
use crisol_orm::Operation;
use crisol_orm::sql::{SqlFragment, SqlParameters};
use crisol_security::{
    DomainPlaceholders, GrantedOperations, PermissionSubject, PredicateAlgebra, SecurityError,
    UserContext,
};
use serde_json::json;

fn predicate(sql: &str) -> SqlFragment {
    SqlFragment::new(sql.to_owned(), SqlParameters::new())
}

#[test]
fn granted_operations_keep_the_named_ones_and_expand_every() {
    let granted = GrantedOperations::parse(" read, confirm ,").unwrap();
    assert!(granted.covers(&Operation::Read) && !granted.covers(&Operation::Write));
    assert_eq!(granted.to_string(), "read,confirm");
    assert_eq!(
        granted.with(&Operation::Write, true).to_string(),
        "read,write,confirm"
    );
    let every = GrantedOperations::parse("*").unwrap();
    assert!(every.covers(&Operation::parse("confirm").unwrap()));
    assert_eq!(
        every.with(&Operation::Read, false).to_string(),
        "create,write,unlink,archive,export,import,print"
    );
    assert!(GrantedOperations::parse("").unwrap().is_empty());
    assert!(GrantedOperations::parse("read,Confirm").is_err());
}

#[test]
fn predicates_fold_constants_and_treat_unknown_as_false() {
    let city = predicate("r0.\"city\" = 'Lima'");
    let (always, never) = (SqlFragment::constant(true), SqlFragment::constant(false));
    assert!(PredicateAlgebra::all(&[city.clone(), never]).is_false());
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
        negated.sql().starts_with("NOT COALESCE("),
        "a NULL comparison must not turn into a match: {}",
        negated.sql()
    );
    let both = PredicateAlgebra::all(&[city, always, predicate("r0.\"active\"")]);
    assert_eq!(both.sql().matches("COALESCE").count(), 2, "{}", both.sql());
}

#[test]
fn placeholders_take_the_subject_s_values_and_refuse_unknown_ones() {
    let subject = PermissionSubject {
        user: Arc::new(UserContext {
            user_id: 7,
            name: "Ana".to_owned(),
            login: "ana".to_owned(),
            language: "es_PE".to_owned(),
            timezone: None,
            session_id: None,
            company_id: 1,
            company_ids: vec![1, 3],
            group_ids: vec![2],
            group_xml_ids: Vec::new(),
        }),
        partner_id: None,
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
