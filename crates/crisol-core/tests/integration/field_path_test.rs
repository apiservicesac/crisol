use crisol_core::{FieldPath, RelatedField};

#[test]
fn a_single_field_has_no_links() {
    let path = FieldPath::new("name");
    assert_eq!((path.first(), path.last()), ("name", "name"));
    assert!(!path.is_nested());
    assert_eq!(path.links().count(), 0);
    assert_eq!(path.after_first(), None);
    assert_eq!(path.before_last(), None);
}

#[test]
fn a_nested_path_answers_its_parts() {
    let path = FieldPath::new("partner_id.country_id.code");
    assert_eq!((path.first(), path.last()), ("partner_id", "code"));
    assert_eq!(
        path.hops().collect::<Vec<_>>(),
        ["partner_id", "country_id", "code"]
    );
    assert_eq!(
        path.links().collect::<Vec<_>>(),
        ["partner_id", "country_id"]
    );
    assert_eq!(path.after_first(), Some(FieldPath::new("country_id.code")));
    assert_eq!(
        path.before_last(),
        Some(FieldPath::new("partner_id.country_id"))
    );
}

#[test]
fn the_first_hop_is_replaced_by_what_it_stands_for() {
    let expansion = FieldPath::new("partner_id.country_id");
    assert_eq!(
        FieldPath::new("country_id.code").replacing_first(&expansion),
        FieldPath::new("partner_id.country_id.code")
    );
    assert_eq!(
        FieldPath::new("country_id").replacing_first(&expansion),
        expansion
    );
}

#[test]
fn only_a_path_of_one_link_can_be_written_through() {
    assert_eq!(
        RelatedField::new("partner_id.lang").write_target("partner_lang"),
        Some(("partner_id", "lang".to_owned()))
    );
    assert_eq!(
        RelatedField::new("partner_id.country_id.code").write_target("code"),
        None
    );
    assert_eq!(
        RelatedField::delegated("partner_id", "email").write_target("email"),
        Some(("partner_id", "email".to_owned()))
    );
}
