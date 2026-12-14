use crisol_module_base_address_extended::services::{StreetFormat, StreetParts};

fn parts(name: &str, number: &str, number2: &str) -> StreetParts {
    StreetParts {
        name: name.to_owned(),
        number: number.to_owned(),
        number2: number2.to_owned(),
    }
}

#[test]
fn streets_split_and_join_following_the_country_format() {
    assert_eq!(
        StreetFormat::parse("Av. Arequipa 123", StreetFormat::DEFAULT),
        parts("Av. Arequipa", "123", "")
    );
    assert_eq!(
        StreetFormat::parse("Av. Arequipa 123/4B", StreetFormat::DEFAULT),
        parts("Av. Arequipa", "123", "4B")
    );
    assert_eq!(
        StreetFormat::parse("Jr. Tarma", StreetFormat::DEFAULT),
        parts("Jr. Tarma", "", "")
    );
    assert_eq!(
        StreetFormat::compose(StreetFormat::DEFAULT, &parts("Av. Arequipa", "123", "")),
        "Av. Arequipa 123"
    );
    assert_eq!(
        StreetFormat::compose(StreetFormat::DEFAULT, &parts("Av. Arequipa", "123", "4B")),
        "Av. Arequipa 123/4B"
    );
    let numbered_first = "%(street_number)s %(street_name)s";
    assert_eq!(
        StreetFormat::parse("221 Baker Street", numbered_first),
        parts("Baker Street", "221", "")
    );
    assert_eq!(
        StreetFormat::compose(numbered_first, &parts("Baker Street", "221", "")),
        "221 Baker Street"
    );
}
