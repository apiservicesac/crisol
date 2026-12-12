use crisol_core::ExternalIdentifier;

#[test]
fn identifiers_are_parsed_once_and_written_back() {
    const COUNTRY: ExternalIdentifier = ExternalIdentifier::from_static("atlas.country_pe");
    let parsed = ExternalIdentifier::parse("atlas.country_pe").unwrap();
    assert_eq!(parsed, COUNTRY);
    assert_eq!((parsed.module(), parsed.name()), ("atlas", "country_pe"));
    assert_eq!(parsed.to_string(), "atlas.country_pe");
    assert_eq!(
        serde_json::to_value(&parsed).unwrap(),
        serde_json::json!("atlas.country_pe")
    );
    assert!(parsed == *"atlas.country_pe");
    assert!(parsed != *"atlas.country");
    assert!(parsed != *"country_pe");
}

#[test]
fn unqualified_identifiers_belong_to_the_current_module() {
    assert_eq!(
        ExternalIdentifier::parse_in("country_pe", "atlas").unwrap(),
        ExternalIdentifier::from_static("atlas.country_pe")
    );
    assert_eq!(
        ExternalIdentifier::parse_in("other.country_pe", "atlas").unwrap(),
        ExternalIdentifier::from_static("other.country_pe")
    );
}

#[test]
fn malformed_identifiers_are_refused() {
    for text in [
        "",
        "country_pe",
        ".country_pe",
        "atlas.",
        "atlas.country.pe",
    ] {
        assert!(ExternalIdentifier::parse(text).is_err(), "`{text}`");
    }
}
