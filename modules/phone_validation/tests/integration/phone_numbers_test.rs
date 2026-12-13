use crisol_module_phone_validation::services::{
    PhoneCountry, PhoneFormat, PhoneNumberError, PhoneNumbers, PhoneSearch,
};

fn peru() -> PhoneCountry {
    PhoneCountry::new("PE", Some(51))
}

#[test]
fn national_numbers_are_read_for_their_country() {
    let formatted = PhoneNumbers::format("987 654 321", &peru(), PhoneFormat::E164).unwrap();
    assert_eq!(formatted, "+51987654321");
    let international =
        PhoneNumbers::format("987654321", &peru(), PhoneFormat::International).unwrap();
    assert_eq!(international, "+51 987 654 321");
    let national = PhoneNumbers::format("+51 987654321", &peru(), PhoneFormat::National).unwrap();
    assert_eq!(national, "987 654 321");
    let lima = PhoneNumbers::format("(01) 411-1111", &peru(), PhoneFormat::International).unwrap();
    assert_eq!(lima, "+51 1 4111111");
}

#[test]
fn numbers_of_another_country_stay_international() {
    let belgian = PhoneNumbers::format("+32 485 11 22 33", &peru(), PhoneFormat::National).unwrap();
    assert_eq!(belgian, "+32 485 11 22 33");
    let rfc = PhoneNumbers::format("+32485112233", &peru(), PhoneFormat::Rfc3966).unwrap();
    assert_eq!(rfc, "tel:+32-485-11-22-33");
}

#[test]
fn numbers_dialed_with_00_or_without_plus_are_read_again_as_international() {
    assert_eq!(
        PhoneNumbers::sanitize("0032485112233", &peru()).as_deref(),
        Some("+32485112233")
    );
    assert_eq!(
        PhoneNumbers::sanitize("32485112233", &peru()).as_deref(),
        Some("+32485112233")
    );
    assert_eq!(
        PhoneNumbers::sanitize("+51987654321", &PhoneCountry::default()).as_deref(),
        Some("+51987654321"),
        "an international number needs no country"
    );
}

#[test]
fn wrong_numbers_give_their_reasons() {
    assert_eq!(
        PhoneNumbers::parse("98", &peru()).err(),
        Some(PhoneNumberError::InvalidPrefix {
            number: "98".to_owned()
        })
    );
    assert_eq!(
        PhoneNumbers::parse("+51 987654321098765432109", &peru()).err(),
        Some(PhoneNumberError::TooLong {
            number: "+51 987654321098765432109".to_owned()
        })
    );
    assert!(matches!(
        PhoneNumbers::parse("+51 987", &peru()),
        Err(PhoneNumberError::TooShort { .. }) | Err(PhoneNumberError::InvalidPrefix { .. })
    ));
    assert!(matches!(
        PhoneNumbers::parse("not a number", &peru()),
        Err(PhoneNumberError::Unparsable { .. })
    ));
    assert_eq!(
        PhoneNumbers::parse("587654321", &peru()).err(),
        Some(PhoneNumberError::InvalidPrefix {
            number: "587654321".to_owned()
        })
    );
    assert_eq!(
        PhoneNumbers::sanitize("987654321", &PhoneCountry::default()),
        None
    );
}

#[test]
fn crafted_inputs_do_not_panic() {
    for input in [
        ".;phone-context=",
        "+dwPAA;phone-context=AA",
        "+",
        "00",
        ";;;",
        "+999999999999999999999",
    ] {
        let _ = PhoneNumbers::parse(input, &peru());
    }
}

#[test]
fn search_terms_lose_their_separators() {
    assert_eq!(PhoneSearch::normalized("(01) 411-1111"), "014111111");
    assert_eq!(PhoneSearch::normalized("0051 987.654/321"), "+51987654321");
}
