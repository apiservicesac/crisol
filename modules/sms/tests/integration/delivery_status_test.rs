use std::collections::HashMap;

use crisol_core::Value;
use crisol_hooks::{ModuleRoute, RouteRequest, RouteResponse};
use crisol_module_base::services::ConfigParameters;
use crisol_module_sms::routes::SmsStatusRoute;
use crisol_module_sms::services::SmsQueue;
use serde_json::json;

use crate::support::{GatewayCatcher, SmsFixture};

#[tokio::test]
async fn gateways_report_deliveries_by_the_id_each_sms_was_sent_with() {
    let gateway = GatewayCatcher::start(&[200]).await;
    let (_fixture, mut environment) = SmsFixture::create("sms_delivery_status").await;
    SmsFixture::use_http_gateway(&mut environment, &gateway.url).await;
    ConfigParameters::set_str(
        &mut environment,
        "sms.http.body",
        Some(r#"{"to": "{{to}}", "text": "{{text}}", "reference": "{{id}}"}"#),
    )
    .await
    .unwrap();
    let partner_id = SmsFixture::contact(&mut environment, "Ana", Some("987 654 321")).await;
    let composer_id = SmsFixture::composer(&mut environment, partner_id, "Su pedido llegó").await;
    environment
        .browse("sms.composer", vec![composer_id])
        .call(&mut environment, "action_send_sms", json!({}))
        .await
        .unwrap();
    let messages = environment
        .search_read(
            "sms.sms",
            &crisol_core::DomainParser::parse(&json!([])).unwrap(),
            &["uuid"],
            &crisol_orm::SearchOptions::new(),
        )
        .await
        .unwrap();
    let uuid = messages[0]
        .get("uuid")
        .and_then(Value::as_text)
        .unwrap()
        .to_owned();
    assert_eq!(uuid.len(), 32);
    SmsQueue::process(&mut environment).await.unwrap();
    let sent = gateway.bodies()[0].clone();
    assert_eq!(sent["reference"], json!(uuid));

    let report = |token: &str| RouteRequest {
        query: HashMap::from([("token".to_owned(), token.to_owned())]),
        body: json!({ "statuses": [{ "uuid": uuid, "state": "delivered" }] }),
        ..RouteRequest::default()
    };
    let refused = SmsStatusRoute
        .handle(&mut environment, &report(""))
        .await
        .unwrap();
    assert!(
        matches!(refused, RouteResponse::Refused(_)),
        "without a configured token every report is refused"
    );
    ConfigParameters::set_str(
        &mut environment,
        SmsStatusRoute::TOKEN_PARAMETER,
        Some("s3cret"),
    )
    .await
    .unwrap();
    let wrong = SmsStatusRoute
        .handle(&mut environment, &report("guess"))
        .await
        .unwrap();
    assert!(matches!(wrong, RouteResponse::Refused(_)));
    let accepted = SmsStatusRoute
        .handle(&mut environment, &report("s3cret"))
        .await
        .unwrap();
    assert_eq!(accepted, RouteResponse::Json(json!({ "updated": 1 })));
    let notifications = environment
        .search_read(
            "mail.notification",
            &crisol_core::DomainParser::parse(&json!([["notification_type", "=", "sms"]])).unwrap(),
            &["notification_status"],
            &crisol_orm::SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(
        notifications[0].get("notification_status"),
        Some(&Value::from("sent"))
    );
}
