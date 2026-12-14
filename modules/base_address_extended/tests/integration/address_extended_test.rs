use crisol_core::{ExternalIdentifier, FieldValues, Value};
use crisol_loader::ViewArchService;
use crisol_module_base::BaseModule;
use crisol_module_base_address_extended::BaseAddressExtendedModule;
use crisol_module_base_address_extended::services::StreetFieldsProcessor;
use crisol_orm::{ViewProcessor, ViewType};
use crisol_testkit::TestDatabase;
use crisol_views::XmlDocumentWriter;

#[tokio::test]
async fn contacts_keep_their_street_parts_and_take_their_city_from_the_list() {
    let database = TestDatabase::with_modules(
        "base_address_extended",
        &[&BaseModule, &BaseAddressExtendedModule],
    )
    .await;
    let mut environment = database.company_environment().await;
    let peru = environment
        .reference(&ExternalIdentifier::parse("base.pe").unwrap())
        .await
        .unwrap();
    let partner = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Andina Textiles")
                    .with("street", "Av. Arequipa 123/4")
                    .with("country_id", peru),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let stored = environment
        .browse("res.partner", vec![partner])
        .read(
            &mut environment,
            &["street_name", "street_number", "street_number2"],
        )
        .await
        .unwrap();
    assert_eq!(
        stored[0].get("street_name"),
        Some(&Value::from("Av. Arequipa"))
    );
    assert_eq!(stored[0].get("street_number"), Some(&Value::from("123")));
    assert_eq!(stored[0].get("street_number2"), Some(&Value::from("4")));

    let changed = environment
        .onchange(
            "res.partner",
            FieldValues::new()
                .with("street_name", "Jr. Tarma")
                .with("street_number", "388")
                .with("street_number2", "")
                .with("country_id", peru),
            Some("street_number"),
        )
        .await
        .unwrap();
    assert_eq!(changed.get("street"), Some(&Value::from("Jr. Tarma 388")));

    let city = environment
        .create(
            "res.city",
            vec![
                FieldValues::new()
                    .with("name", "Arequipa")
                    .with("zipcode", "04001")
                    .with("country_id", peru),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let chosen = environment
        .onchange(
            "res.partner",
            FieldValues::new().with("city_id", city),
            Some("city_id"),
        )
        .await
        .unwrap();
    assert_eq!(chosen.get("city"), Some(&Value::from("Arequipa")));
    assert_eq!(chosen.get("zip"), Some(&Value::from("04001")));

    let company = environment
        .reference(&ExternalIdentifier::parse("base.main_company").unwrap())
        .await
        .unwrap();
    environment
        .browse("res.company", vec![company])
        .write(
            &mut environment,
            FieldValues::new().with("country_id", peru),
        )
        .await
        .unwrap();
    environment
        .browse("res.country", vec![peru])
        .write(
            &mut environment,
            FieldValues::new().with("enforce_cities", true),
        )
        .await
        .unwrap();
    let mut arch = ViewArchService::resolve(
        &mut environment,
        &ExternalIdentifier::from_static("base.view_partner_form"),
    )
    .await
    .unwrap();
    StreetFieldsProcessor
        .process(&mut environment, "res.partner", ViewType::Form, &mut arch)
        .await
        .unwrap();
    let form = XmlDocumentWriter::write(&arch);
    assert!(
        form.contains(r#"name="street_name""#) && form.contains(r#"name="street_number2""#),
        "{form}"
    );
    assert!(
        form.contains(r#"name="city_id""#),
        "a country that enforces cities picks them from the list"
    );
}
