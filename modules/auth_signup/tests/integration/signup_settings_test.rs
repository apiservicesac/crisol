use crisol_core::{ExternalIdentifier, Value};
use crisol_hooks::{ModuleRoute, RouteRequest, RouteResponse};
use crisol_module_auth_signup::AuthSignupModule;
use crisol_module_auth_signup::routes::{FreeSignupRoute, PasswordResetRoute, SignupOptionsRoute};
use crisol_module_auth_signup::services::SignupPolicy;
use crisol_module_base::BaseModule;
use crisol_module_base::services::ConfigParameters;
use crisol_module_bus::BusModule;
use crisol_module_mail::MailModule;
use crisol_testkit::TestDatabase;
use serde_json::json;

fn body(value: serde_json::Value) -> RouteRequest {
    RouteRequest {
        body: value,
        ..RouteRequest::default()
    }
}

#[tokio::test]
async fn the_settings_choose_password_reset_and_free_sign_up() {
    let database = TestDatabase::with_modules(
        "auth_signup_settings",
        &[&BaseModule, &BusModule, &MailModule, &AuthSignupModule],
    )
    .await;
    let mut environment = database.environment().await;
    let options = SignupOptionsRoute
        .handle(&mut environment, &RouteRequest::default())
        .await
        .unwrap();
    assert_eq!(
        options,
        RouteResponse::Json(json!({ "reset_password": true, "uninvited_signup": false }))
    );

    ConfigParameters::set_bool(
        &mut environment,
        SignupPolicy::RESET_PASSWORD_PARAMETER,
        Some(false),
    )
    .await
    .unwrap();
    let reset = PasswordResetRoute
        .handle(&mut environment, &body(json!({ "login": "admin" })))
        .await
        .unwrap();
    assert!(matches!(reset, RouteResponse::Refused(_)));

    let signup = json!({ "name": "Lucía Quispe", "login": "Lucia@Andina.example", "password": "clave-larga" });
    let refused = FreeSignupRoute
        .handle(&mut environment, &body(signup.clone()))
        .await
        .unwrap();
    assert!(
        matches!(refused, RouteResponse::Refused(_)),
        "sign up is on invitation by default"
    );

    ConfigParameters::set_str(
        &mut environment,
        SignupPolicy::INVITATION_SCOPE_PARAMETER,
        Some(SignupPolicy::FREE_SIGNUP),
    )
    .await
    .unwrap();
    let short = FreeSignupRoute
        .handle(
            &mut environment,
            &body(json!({ "name": "Ana", "login": "ana@andina.example", "password": "corta" })),
        )
        .await;
    assert!(short.is_err());
    let RouteResponse::SignIn { user_id } = FreeSignupRoute
        .handle(&mut environment, &body(signup.clone()))
        .await
        .unwrap()
    else {
        panic!("a free sign up signs in");
    };
    let user = environment
        .browse("res.users", vec![user_id])
        .read(&mut environment, &["login", "group_ids"])
        .await
        .unwrap();
    assert_eq!(
        user[0].get("login"),
        Some(&Value::from("lucia@andina.example"))
    );
    let portal = environment
        .reference(&ExternalIdentifier::from_static("base.group_portal"))
        .await
        .unwrap();
    assert_eq!(
        user[0].get("group_ids"),
        Some(&Value::Ids(vec![portal])),
        "new accounts are portal users"
    );
    assert!(
        FreeSignupRoute
            .handle(&mut environment, &body(signup))
            .await
            .is_err(),
        "the email is taken"
    );
}
