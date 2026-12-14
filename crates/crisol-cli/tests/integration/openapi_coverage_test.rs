use std::path::Path;

use crisol_hooks::{RouteMethod, Routes};
use crisol_module_analytic::AnalyticModule;
use crisol_module_auth_signup::AuthSignupModule;
use crisol_module_auth_totp::AuthTotpModule;
use crisol_module_auth_totp_mail::AuthTotpMailModule;
use crisol_module_base::BaseModule;
use crisol_module_base_address_extended::BaseAddressExtendedModule;
use crisol_module_base_import::BaseImportModule;
use crisol_module_bus::BusModule;
use crisol_module_certificate::CertificateModule;
use crisol_module_digest::DigestModule;
use crisol_module_l10n_pe::L10nPeModule;
use crisol_module_mail::MailModule;
use crisol_module_phone_validation::PhoneValidationModule;
use crisol_module_portal::PortalModule;
use crisol_module_product::ProductModule;
use crisol_module_resource::ResourceModule;
use crisol_module_sms::SmsModule;
use crisol_module_uom::UomModule;
use crisol_module_web::WebModule;
use crisol_orm::{Module, RegistryBuilder};
use crisol_server::OpenApiDocument;
use serde_json::Value;

fn shape(path: &str) -> String {
    let mut shape = String::new();
    let mut in_parameter = false;
    for character in path.chars() {
        match character {
            '{' => {
                in_parameter = true;
                shape.push('{');
            }
            '}' => {
                in_parameter = false;
                shape.push('}');
            }
            _ if in_parameter => {}
            other => shape.push(other),
        }
    }
    shape
}

fn router_routes() -> Vec<(String, String)> {
    let source = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../crisol-server/src/crisol_server.rs"),
    )
    .unwrap();
    source
        .split(".route(")
        .skip(1)
        .map(|declaration| {
            let mut parts = declaration.trim_start().splitn(3, '"');
            let (_, path, rest) = (parts.next(), parts.next().unwrap(), parts.next().unwrap());
            let method = rest
                .trim_start_matches([',', ' ', '\n'])
                .split('(')
                .next()
                .unwrap()
                .trim()
                .to_owned();
            let full = match path.starts_with("/api/") {
                true => path.to_owned(),
                false => format!("/api/v1{path}"),
            };
            (method, full)
        })
        .collect()
}

fn references(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::Object(object) => {
            for (key, item) in object {
                match (key.as_str(), item) {
                    ("$ref", Value::String(reference)) => found.push(reference.clone()),
                    _ => references(item, found),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| references(item, found)),
        _ => {}
    }
}

#[test]
fn the_openapi_document_describes_every_route() {
    let modules: [&dyn Module; 19] = [
        &BaseModule,
        &WebModule,
        &L10nPeModule,
        &BusModule,
        &BaseImportModule,
        &BaseAddressExtendedModule,
        &UomModule,
        &ResourceModule,
        &ProductModule,
        &AnalyticModule,
        &CertificateModule,
        &PortalModule,
        &DigestModule,
        &MailModule,
        &AuthSignupModule,
        &PhoneValidationModule,
        &SmsModule,
        &AuthTotpModule,
        &AuthTotpMailModule,
    ];
    let names: Vec<String> = modules
        .iter()
        .map(|module| module.manifest().name)
        .collect();
    let registry = RegistryBuilder::build(&modules, &names).unwrap();
    let document = OpenApiDocument::of(&registry);
    let paths = document["paths"].as_object().unwrap();
    let documented = |method: &str, path: &str| {
        paths
            .iter()
            .find(|(documented, _)| shape(documented) == shape(path))
            .and_then(|(_, operations)| operations.get(method))
    };

    let mut expected = router_routes();
    expected.retain(|(_, path)| path != "/api/openapi.json");
    assert!(expected.len() > 20, "the router was read: {expected:?}");
    let module_routes: Vec<(String, String)> = Routes::of(&registry)
        .iter()
        .map(|route| {
            let method = match route.method() {
                RouteMethod::Get => "get",
                RouteMethod::Post => "post",
            };
            (method.to_owned(), format!("/api/v1{}", route.path()))
        })
        .collect();
    for route in [
        "/api/v1/auth/signup",
        "/api/v1/auth/reset_password",
        "/api/v1/session/mfa",
        "/api/v1/session/mfa/resend",
    ] {
        assert!(
            module_routes.iter().any(|(_, path)| path == route),
            "{route} is a module route"
        );
    }
    expected.extend(module_routes);

    let mut problems = Vec::new();
    for (method, path) in &expected {
        let Some(operation) = documented(method, path) else {
            problems.push(format!("{method} {path} is missing"));
            continue;
        };
        if operation["summary"].as_str().unwrap_or_default().is_empty() {
            problems.push(format!("{method} {path} has no summary"));
        }
        let responses = operation["responses"].as_object().unwrap();
        let success = responses
            .iter()
            .find(|(status, _)| status.starts_with('2') || status.as_str() == "101");
        match success {
            None => problems.push(format!("{method} {path} answers no success")),
            Some((status, answer))
                if !matches!(status.as_str(), "204" | "101") && answer.get("content").is_none() =>
            {
                problems.push(format!("{method} {path} answers {status} without a schema"))
            }
            Some(_) => {}
        }
        if !responses.contains_key("500") {
            problems.push(format!("{method} {path} lacks the error answers"));
        }
    }
    for (method, path) in [
        ("post", "/api/v1/models/{model}/search_read"),
        ("post", "/api/v1/models/{model}/call/{method}"),
        ("post", "/api/v1/session/login"),
        ("post", "/api/v1/auth/signup"),
        ("post", "/api/v1/auth/reset_password"),
        ("post", "/api/v1/session/mfa"),
        ("post", "/api/v1/attachments"),
    ] {
        if documented(method, path)
            .and_then(|operation| operation.get("requestBody"))
            .is_none()
        {
            problems.push(format!("{method} {path} has no request body"));
        }
    }
    let signup_token = documented("get", "/api/v1/auth/signup").unwrap()["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .any(|parameter| parameter["name"] == "token" && parameter["in"] == "query");
    assert!(
        signup_token,
        "GET /auth/signup reads its token from the query"
    );

    let mut found = Vec::new();
    references(&document, &mut found);
    for reference in found {
        let pointer = reference.trim_start_matches('#');
        if document.pointer(pointer).is_none() {
            problems.push(format!("{reference} does not resolve"));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}
