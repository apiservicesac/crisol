use crisol_core::{DomainParser, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_base::services::{ConfigParameters, XmlReferences};
use crisol_module_mail::MailModule;
use crisol_module_phone_validation::PhoneValidationModule;
use crisol_module_sms::SmsModule;
use crisol_orm::{Environment, SearchOptions};
use crisol_testkit::TestDatabase;
use serde_json::json;

/// A database with `sms` installed, the main company in Peru.
pub struct SmsFixture {
    pub database: TestDatabase,
}

impl SmsFixture {
    /// Computed fields of the composer that a save does not send.
    pub const NOT_STORED: [&'static str; 2] =
        ["recipient_single_description", "recipient_single_valid"];

    pub async fn create(label: &str) -> (Self, Environment) {
        let database = TestDatabase::installed_from_template(
            "sms",
            label,
            &[&BaseModule, &MailModule, &PhoneValidationModule, &SmsModule],
            &["sms"],
        )
        .await;
        let mut environment = database
            .environment()
            .await
            .with_companies(vec![1])
            .with_company(1);
        let admin = XmlReferences::record_id(&mut environment, "base.user_admin")
            .await
            .unwrap();
        let mut environment = environment.with_user(admin);
        let peru = Self::peru(&mut environment).await;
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
                FieldValues::new().with("country_id", peru),
            )
            .await
            .unwrap();
        (Self { database }, environment)
    }

    pub async fn peru(environment: &mut Environment) -> i64 {
        XmlReferences::record_id(environment, "base.pe")
            .await
            .unwrap()
    }

    /// The HTTP provider pointing at `url`.
    pub async fn use_http_gateway(environment: &mut Environment, url: &str) {
        for (key, value) in [
            ("sms.provider", "http"),
            ("sms.http.url", url),
            ("sms.http.auth_header", "Authorization: Bearer test-token"),
            (
                "sms.http.body",
                r#"{"phone": "{{to}}", "message": "{{text}}", "sender": "Crisol"}"#,
            ),
        ] {
            ConfigParameters::set_str(environment, key, Some(value))
                .await
                .unwrap();
        }
    }

    pub async fn contact(environment: &mut Environment, name: &str, phone: Option<&str>) -> i64 {
        let mut values = FieldValues::new().with("name", name);
        if let Some(phone) = phone {
            values.insert("phone", Value::from(phone));
        }
        environment
            .create("res.partner", vec![values])
            .await
            .unwrap()
            .ids()[0]
    }

    /// Opens the Send SMS dialog on a contact as the web client does and
    /// answers the composer's id.
    pub async fn composer(environment: &mut Environment, partner_id: i64, body: &str) -> i64 {
        let action = environment
            .browse("res.partner", vec![partner_id])
            .call(
                environment,
                "action_send_sms",
                json!({"number_field_name": "phone"}),
            )
            .await
            .unwrap();
        let mut values = FieldValues::new().with("body", body);
        for (key, value) in action["context"].as_object().unwrap() {
            if let Some(field) = key.strip_prefix("default_") {
                let value = match value {
                    serde_json::Value::String(text) => Value::from(text.as_str()),
                    serde_json::Value::Number(number) => {
                        Value::Integer(number.as_i64().unwrap_or_default())
                    }
                    _ => continue,
                };
                values.insert(field, value);
            }
        }
        let defaults = environment
            .onchange("sms.composer", values.clone(), None)
            .await
            .unwrap();
        for (field, value) in defaults.iter() {
            if !Self::NOT_STORED.contains(&field) {
                values.insert(field, value.clone());
            }
        }
        environment
            .create("sms.composer", vec![values])
            .await
            .unwrap()
            .ids()[0]
    }

    /// Every `sms.sms` with the fields the tests look at.
    pub async fn messages(environment: &mut Environment) -> Vec<FieldValues> {
        environment
            .search_read(
                "sms.sms",
                &DomainParser::parse(&json!([])).unwrap(),
                &[
                    "number",
                    "body",
                    "state",
                    "partner_id",
                    "failure_type",
                    "failure_reason",
                    "retry_count",
                    "to_delete",
                    "mail_message_id",
                ],
                &SearchOptions::new().order("id"),
            )
            .await
            .unwrap()
    }

    /// The SMS notifications, oldest first.
    pub async fn notifications(environment: &mut Environment) -> Vec<FieldValues> {
        environment
            .search_read(
                "mail.notification",
                &DomainParser::parse(&json!([["notification_type", "=", "sms"]])).unwrap(),
                &[
                    "notification_status",
                    "sms_number",
                    "res_partner_id",
                    "failure_type",
                    "sms_id_int",
                ],
                &SearchOptions::new().order("id"),
            )
            .await
            .unwrap()
    }
}
