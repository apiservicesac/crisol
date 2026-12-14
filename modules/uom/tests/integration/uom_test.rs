use crisol_core::{ExternalIdentifier, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_uom::UomModule;
use crisol_module_uom::services::UomConversion;
use crisol_testkit::TestDatabase;
use serde_json::json;

#[tokio::test]
async fn units_convert_through_their_reference_and_round_to_the_target() {
    let database = TestDatabase::with_modules("uom_conversion", &[&BaseModule, &UomModule]).await;
    let mut environment = database.environment().await;
    let unit = |name: &str| ExternalIdentifier::parse(&format!("uom.{name}")).unwrap();
    let units = environment
        .reference(&unit("product_uom_unit"))
        .await
        .unwrap();
    let dozens = environment
        .reference(&unit("product_uom_dozen"))
        .await
        .unwrap();
    let grams = environment
        .reference(&unit("product_uom_gram"))
        .await
        .unwrap();
    let kilos = environment
        .reference(&unit("product_uom_kgm"))
        .await
        .unwrap();

    let crate_of_two_dozens = environment
        .create(
            "uom.uom",
            vec![
                FieldValues::new()
                    .with("name", "Box of 2 dozens")
                    .with("relative_factor", Value::Float(2.0))
                    .with("relative_uom_id", dozens),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let factor = environment
        .browse("uom.uom", vec![crate_of_two_dozens])
        .read(&mut environment, &["factor"])
        .await
        .unwrap();
    assert_eq!(factor[0].get("factor"), Some(&Value::Float(24.0)));

    assert_eq!(
        UomConversion::convert(&mut environment, 2.0, dozens, units, true)
            .await
            .unwrap(),
        24.0
    );
    assert_eq!(
        UomConversion::convert(&mut environment, 3.0, crate_of_two_dozens, dozens, true)
            .await
            .unwrap(),
        6.0
    );
    assert_eq!(
        UomConversion::convert(&mut environment, 1250.0, grams, kilos, true)
            .await
            .unwrap(),
        1.25
    );
    assert_eq!(
        UomConversion::convert(&mut environment, 7.0, units, dozens, true)
            .await
            .unwrap(),
        0.58
    );
    assert!(
        UomConversion::convert(&mut environment, 1.0, kilos, units, true)
            .await
            .is_err()
    );

    let through_api = environment
        .browse("uom.uom", vec![grams])
        .call(
            &mut environment,
            "compute_quantity",
            json!({ "quantity": 500.0, "to_unit": kilos }),
        )
        .await
        .unwrap();
    assert_eq!(through_api, json!(0.5));
    assert!(
        environment
            .create(
                "uom.uom",
                vec![
                    FieldValues::new()
                        .with("name", "Nothing")
                        .with("relative_factor", Value::Float(0.0))
                ]
            )
            .await
            .is_err()
    );
}
