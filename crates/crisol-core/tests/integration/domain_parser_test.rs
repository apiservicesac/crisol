use crisol_core::{Domain, DomainOperator, DomainParser, StoredDomain};
use serde_json::json;

#[test]
fn implicit_and_between_leaves() {
    let domain =
        DomainParser::parse(&json!([["state", "=", "sale"], ["amount", ">", 10]])).unwrap();
    let Domain::And(terms) = domain else {
        panic!("expected AND")
    };
    assert_eq!(terms.len(), 2);
}

#[test]
fn prefix_or_and_not() {
    let domain = DomainParser::parse(&json!([
        "|",
        ["name", "ilike", "a"],
        "!",
        ["active", "=", true]
    ]))
    .unwrap();
    let Domain::Or(terms) = domain else {
        panic!("expected OR")
    };
    assert!(matches!(terms[1], Domain::Not(_)));
}

#[test]
fn dotted_path_is_split() {
    let domain = DomainParser::parse(&json!([["partner_id.name", "=", "Acme"]])).unwrap();
    let Domain::Condition(condition) = domain else {
        panic!("expected condition")
    };
    assert_eq!(condition.path, vec!["partner_id", "name"]);
    assert_eq!(condition.operator, DomainOperator::Equal);
}

#[test]
fn rejects_unknown_operator_and_dangling_operator() {
    assert!(DomainParser::parse(&json!([["a", "~", 1]])).is_err());
    assert!(DomainParser::parse(&json!(["|", ["a", "=", 1]])).is_err());
}

#[test]
fn constant_leaves() {
    assert_eq!(
        DomainParser::parse(&json!([[1, "=", 1]])).unwrap(),
        Domain::True
    );
    assert_eq!(
        DomainParser::parse(&json!([[0, "=", 1]])).unwrap(),
        Domain::False
    );
}

#[test]
fn stored_domains_are_parsed_once_and_know_when_they_keep_everything() {
    for everything in ["", "  ", "[]", " [ ] "] {
        let stored = StoredDomain::parse(everything).unwrap();
        assert!(stored.is_everything(), "{everything:?}");
        assert_eq!(stored.text(), everything);
        assert_eq!(stored.domain().unwrap(), Domain::True);
    }
    let stored = StoredDomain::parse(r#"[["city", "=", "Lima"]]"#).unwrap();
    assert!(!stored.is_everything());
    assert_eq!(
        stored.domain().unwrap(),
        Domain::equal("city", json!("Lima"))
    );
    assert!(StoredDomain::parse("[[").is_err());
}
