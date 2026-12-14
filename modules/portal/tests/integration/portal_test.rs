use std::collections::HashMap;

use crisol_core::{Domain, ExternalIdentifier, FieldValues, ModuleManifest, Value};
use crisol_hooks::{ModuleRoute, RouteRequest, RouteResponse};
use crisol_macros::model;
use crisol_module_auth_signup::AuthSignupModule;
use crisol_module_base::BaseModule;
use crisol_module_bus::BusModule;
use crisol_module_mail::MailModule;
use crisol_module_portal::PortalModule;
use crisol_module_portal::models::PortalMixin;
use crisol_module_portal::routes::PortalDocumentRoute;
use crisol_module_portal::services::PortalAccess;
use crisol_orm::{Environment, Module, RegistryBuilder, SearchOptions};
use crisol_testkit::{SmtpCatcher, TestDatabase};
use crisol_transport::EgressPolicy;
use serde_json::json;

#[model(name = "test.portal.document", description = "Shared Test Document", inherit = PortalMixin::NAME)]
pub struct SharedDocument {
    pub id: i64,
    #[field(string = "Name")]
    pub name: Option<String>,
}

struct SharedDocumentModule;

impl Module for SharedDocumentModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("portal_documents", "1.0.0", "Shared documents").depends(&["portal"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(SharedDocument::definition());
    }
}

async fn database(label: &str, catcher: &SmtpCatcher) -> (TestDatabase, Environment) {
    let database = TestDatabase::with_modules(
        label,
        &[
            &BaseModule,
            &BusModule,
            &MailModule,
            &AuthSignupModule,
            &PortalModule,
            &SharedDocumentModule,
        ],
    )
    .await;
    let mut environment = database.company_environment().await;
    let create = async |environment: &mut Environment, model: &str, values: FieldValues| {
        environment.create(model, vec![values]).await.unwrap().ids()[0]
    };
    create(
        &mut environment,
        "ir.mail_server",
        FieldValues::new()
            .with("name", "Catcher")
            .with("smtp_host", SmtpCatcher::HOST)
            .with("smtp_port", i64::from(catcher.port))
            .with("smtp_encryption", "none"),
    )
    .await;
    create(
        &mut environment,
        "ir.config_parameter",
        FieldValues::new()
            .with("key", "web.base.url")
            .with("value", "https://erp.example.com"),
    )
    .await;
    create(
        &mut environment,
        "ir.config_parameter",
        FieldValues::new()
            .with("key", "mail.default.from")
            .with("value", "notifications@company.example"),
    )
    .await;
    let company_partner = environment
        .browse("res.company", vec![1])
        .read(&mut environment, &["partner_id"])
        .await
        .unwrap()[0]
        .get("partner_id")
        .and_then(Value::as_integer)
        .unwrap();
    environment
        .browse("res.partner", vec![company_partner])
        .write(
            &mut environment,
            FieldValues::new().with("email", "info@company.example"),
        )
        .await
        .unwrap();
    (database, environment)
}

async fn partner(environment: &mut Environment, name: &str, email: Option<&str>) -> i64 {
    let mut values = FieldValues::new().with("name", name);
    if let Some(email) = email {
        values = values.with("email", email);
    }
    environment
        .create("res.partner", vec![values])
        .await
        .unwrap()
        .ids()[0]
}

async fn run_wizard(
    environment: &mut Environment,
    partners: &[i64],
    method: &str,
) -> Result<serde_json::Value, crisol_orm::OrmError> {
    let wizard = environment
        .create(
            "portal.wizard",
            vec![FieldValues::new().with("partner_ids", Value::Ids(partners.to_vec()))],
        )
        .await
        .unwrap()
        .ids()[0];
    environment
        .browse("portal.wizard", vec![wizard])
        .call(environment, method, json!({}))
        .await
}

async fn users_of(environment: &mut Environment, partner: i64) -> Vec<FieldValues> {
    environment
        .search_read(
            "res.users",
            &Domain::equal("partner_id", json!(partner))
                .and(Domain::is_in("active", json!([true, false]))),
            &["active", "group_ids", "login"],
            &SearchOptions::new(),
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn contacts_get_and_lose_portal_access() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment) = database("portal_access", &catcher).await;
    let customer = partner(
        &mut environment,
        "Lucía Ramos",
        Some("Lucía Ramos <lucia@cliente.example>"),
    )
    .await;
    run_wizard(&mut environment, &[customer], "action_grant_access")
        .await
        .unwrap();

    let users = users_of(&mut environment, customer).await;
    assert_eq!(users.len(), 1);
    assert_eq!(
        users[0].get("login"),
        Some(&Value::from("lucia@cliente.example"))
    );
    let portal = environment
        .reference(&ExternalIdentifier::from_static("base.group_portal"))
        .await
        .unwrap();
    assert_eq!(users[0].get("group_ids"), Some(&Value::Ids(vec![portal])));
    assert_eq!(
        catcher.messages().len(),
        1,
        "the new portal user is invited"
    );

    run_wizard(&mut environment, &[customer], "action_revoke_access")
        .await
        .unwrap();
    assert_eq!(
        users_of(&mut environment, customer).await[0].get("active"),
        Some(&Value::Boolean(false))
    );
    run_wizard(&mut environment, &[customer], "action_grant_access")
        .await
        .unwrap();
    let again = users_of(&mut environment, customer).await;
    assert_eq!(
        again.len(),
        1,
        "the archived user comes back instead of a new one"
    );
    assert_eq!(again[0].get("active"), Some(&Value::Boolean(true)));
    assert_eq!(catcher.messages().len(), 2);

    let no_email = partner(&mut environment, "Sin correo", None).await;
    assert!(
        run_wizard(&mut environment, &[no_email], "action_grant_access")
            .await
            .is_err()
    );
    let internal_group = environment
        .reference(&ExternalIdentifier::from_static("base.group_user"))
        .await
        .unwrap();
    let employee = environment
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("name", "Empleado")
                    .with("login", "empleado@company.example")
                    .with("email", "empleado@company.example")
                    .with("group_ids", Value::Ids(vec![internal_group])),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let admin_partner = environment
        .browse("res.users", vec![employee])
        .read(&mut environment, &["partner_id"])
        .await
        .unwrap()[0]
        .get("partner_id")
        .and_then(Value::as_integer)
        .unwrap();
    assert!(
        run_wizard(&mut environment, &[admin_partner], "action_grant_access")
            .await
            .is_err(),
        "internal users stay internal"
    );
}

#[tokio::test]
async fn shared_documents_open_with_their_token_only() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment) = database("portal_share", &catcher).await;
    let document = environment
        .create(
            "test.portal.document",
            vec![FieldValues::new().with("name", "Cotización 12")],
        )
        .await
        .unwrap()
        .ids()[0];
    let customer = partner(
        &mut environment,
        "Lucía Ramos",
        Some("lucia@cliente.example"),
    )
    .await;
    let share = environment
        .create(
            "portal.share",
            vec![
                FieldValues::new()
                    .with("res_model", "test.portal.document")
                    .with("res_id", document)
                    .with("partner_ids", Value::Ids(vec![customer]))
                    .with("note", "Revise el detalle, por favor."),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    environment
        .browse("portal.share", vec![share])
        .call(&mut environment, "action_send_mail", json!({}))
        .await
        .unwrap();
    let messages = catcher.messages();
    assert_eq!(messages.len(), 1);
    let unfolded = messages[0].replace("=\r\n", "").replace("=3D", "=");
    let prefix = format!(
        "https://erp.example.com/portal/document/test.portal.document/{document}?access_token="
    );
    let start = unfolded.find(&prefix).expect("the email carries the link") + prefix.len();
    let token: String = unfolded[start..]
        .chars()
        .take_while(|character| {
            character.is_ascii_alphanumeric() || *character == '-' || *character == '_'
        })
        .collect();
    assert!(
        PortalAccess::grants(&mut environment, "test.portal.document", document, &token)
            .await
            .unwrap()
    );
    assert!(
        !PortalAccess::grants(&mut environment, "test.portal.document", document, "guess")
            .await
            .unwrap()
    );
    assert!(
        !PortalAccess::grants(&mut environment, "res.partner", customer, &token)
            .await
            .unwrap(),
        "models without the mixin never open"
    );

    let url = environment
        .browse("test.portal.document", vec![document])
        .call(&mut environment, "get_share_url", json!({}))
        .await
        .unwrap();
    assert_eq!(
        url,
        json!([format!("{prefix}{token}")]),
        "the token stays the same"
    );

    let request = |token: &str| RouteRequest {
        query: HashMap::from([("access_token".to_owned(), token.to_owned())]),
        path_parameters: HashMap::from([
            ("model".to_owned(), "test.portal.document".to_owned()),
            ("id".to_owned(), document.to_string()),
        ]),
        ..RouteRequest::default()
    };
    match PortalDocumentRoute
        .handle(&mut environment, &request("guess"))
        .await
        .unwrap()
    {
        RouteResponse::NotFound(message) => assert!(message.contains("link expired")),
        _ => panic!("a wrong token opens nothing"),
    }
    match PortalDocumentRoute
        .handle(&mut environment, &request(&token))
        .await
        .unwrap()
    {
        RouteResponse::NotFound(message) => assert!(message.contains("nothing to print")),
        _ => panic!("a document without a report has nothing to show"),
    }
}

#[tokio::test]
async fn portal_users_edit_their_own_details() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment) = database("portal_details", &catcher).await;
    let customer = partner(
        &mut environment,
        "Lucía Ramos",
        Some("lucia@cliente.example"),
    )
    .await;
    run_wizard(&mut environment, &[customer], "action_grant_access")
        .await
        .unwrap();
    let user = users_of(&mut environment, customer).await[0]
        .get("id")
        .and_then(Value::as_integer)
        .unwrap();
    let mut portal = environment.with_context(|context| context.with_user(user));
    let details = portal
        .browse("portal.account", Vec::new())
        .call(&mut portal, "get_details", json!({}))
        .await
        .unwrap();
    assert_eq!(details["details"]["name"], json!("Lucía Ramos"));
    assert!(
        details["countries"]
            .as_array()
            .is_some_and(|countries| !countries.is_empty())
    );

    let saved = portal
        .browse("portal.account", Vec::new())
        .call(
            &mut portal,
            "save_details",
            json!({"details": {"name": "Lucía Ramos Díaz", "email": "lucia@cliente.example", "city": "Cusco", "phone": ""}}),
        )
        .await
        .unwrap();
    assert_eq!(saved["details"]["city"], json!("Cusco"));
    assert_eq!(saved["details"]["name"], json!("Lucía Ramos Díaz"));
    let missing = portal
        .browse("portal.account", Vec::new())
        .call(
            &mut portal,
            "save_details",
            json!({"details": {"name": "", "email": "x@y.example"}}),
        )
        .await;
    assert!(missing.is_err());
}
