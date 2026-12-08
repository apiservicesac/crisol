use crisol_core::DomainParser;
use proptest::prelude::*;
use serde_json::{Value as Json, json};

/// JSON shaped like domains: operators, conditions with any operator and
/// value, nested lists, and the odd scalar.
fn domain_json() -> impl Strategy<Value = Json> {
    let scalar = prop_oneof![
        Just(Json::Null),
        any::<bool>().prop_map(Json::from),
        any::<i64>().prop_map(Json::from),
        "\\PC{0,6}".prop_map(Json::from),
        prop_oneof![Just("&"), Just("|"), Just("!")].prop_map(Json::from),
    ];
    let condition = (
        "[a-z_.]{0,8}",
        prop_oneof![
            Just("="),
            Just("!="),
            Just("in"),
            Just("not in"),
            Just("ilike"),
            Just("child_of"),
            Just("<"),
            Just("??"),
        ],
        scalar.clone(),
    )
        .prop_map(|(field, operator, value)| json!([field, operator, value]));
    let item = prop_oneof![scalar, condition];
    item.prop_recursive(3, 24, 4, |inner| {
        prop::collection::vec(inner, 0..4).prop_map(Json::Array)
    })
}

proptest! {
    /// Domains come from clients and data files: any JSON is a domain or an
    /// error, never a panic.
    #[test]
    fn any_json_parses_or_fails_cleanly(domain in domain_json()) {
        let _ = DomainParser::parse(&domain);
    }

    #[test]
    fn any_text_parses_or_fails_cleanly(text in "\\PC{0,40}") {
        let _ = DomainParser::parse_text(&text);
    }
}
