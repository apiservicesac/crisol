use crisol_module_base::BaseModule;
use crisol_module_base::services::ConfigParameters;
use crisol_testkit::TestDatabase;

#[tokio::test]
async fn parameters_are_read_and_written_with_their_type() {
    let database = TestDatabase::with_modules("base_config_parameters", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    assert_eq!(
        ConfigParameters::get_str(&mut environment, "web.base.url")
            .await
            .unwrap(),
        None
    );

    ConfigParameters::set_str(
        &mut environment,
        "web.base.url",
        Some("https://crisol.test"),
    )
    .await
    .unwrap();
    ConfigParameters::set_int(&mut environment, "base.login_cooldown_after", Some(10))
        .await
        .unwrap();
    ConfigParameters::set_float(&mut environment, "sale.discount_rate", Some(0.5))
        .await
        .unwrap();
    ConfigParameters::set_bool(&mut environment, "base_setup.show_effect", Some(true))
        .await
        .unwrap();
    assert_eq!(
        ConfigParameters::get_str(&mut environment, "web.base.url")
            .await
            .unwrap()
            .as_deref(),
        Some("https://crisol.test")
    );
    assert_eq!(
        ConfigParameters::get_int(&mut environment, "base.login_cooldown_after")
            .await
            .unwrap(),
        Some(10)
    );
    assert_eq!(
        ConfigParameters::get_float(&mut environment, "sale.discount_rate")
            .await
            .unwrap(),
        Some(0.5)
    );
    assert_eq!(
        ConfigParameters::get_bool(&mut environment, "base_setup.show_effect")
            .await
            .unwrap(),
        Some(true)
    );
    assert_eq!(
        ConfigParameters::get_str(&mut environment, "base_setup.show_effect")
            .await
            .unwrap()
            .as_deref(),
        Some("True"),
        "stored as Odoo stores it"
    );
    assert_eq!(
        ConfigParameters::get_int(&mut environment, "web.base.url")
            .await
            .unwrap(),
        None,
        "a value of another type reads as missing"
    );

    ConfigParameters::set_bool(&mut environment, "base_setup.show_effect", None)
        .await
        .unwrap();
    assert_eq!(
        ConfigParameters::get_bool(&mut environment, "base_setup.show_effect")
            .await
            .unwrap(),
        None
    );
    ConfigParameters::set_str(&mut environment, "base_setup.show_effect", Some("off"))
        .await
        .unwrap();
    assert_eq!(
        ConfigParameters::get_bool(&mut environment, "base_setup.show_effect")
            .await
            .unwrap(),
        Some(false)
    );
}
