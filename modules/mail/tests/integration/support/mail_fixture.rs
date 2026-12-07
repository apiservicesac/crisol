use std::sync::Arc;

use crisol_core::{DomainParser, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_base::services::XmlReferences;
use crisol_module_mail::MailModule;
use crisol_orm::{Environment, SearchOptions};
use crisol_security::{PermissionEngine, UserContextLoader};
use crisol_testkit::TestDatabase;
use serde_json::{Value as Json, json};

/// A database with `mail` installed, its users and their environments.
pub(crate) struct MailFixture {
    pub database: TestDatabase,
    pub engine: Arc<PermissionEngine>,
}

impl MailFixture {
    pub(crate) async fn create(label: &str) -> Self {
        let database = TestDatabase::installed_from_template(
            "mail",
            label,
            &[&BaseModule, &MailModule],
            &["mail"],
        )
        .await;
        Self {
            database,
            engine: PermissionEngine::new(),
        }
    }

    /// The superuser, in the main company.
    pub(crate) async fn superuser(&self) -> Environment {
        self.database
            .environment()
            .await
            .with_companies(vec![1])
            .with_company(1)
    }

    /// An environment of the user with their permissions.
    pub(crate) async fn as_user(&self, user_id: i64) -> Environment {
        let mut environment = self.database.environment().await;
        let user = UserContextLoader::load(&mut environment, user_id)
            .await
            .unwrap();
        let policy = self.engine.policy(&mut environment, &user).await.unwrap();
        environment
            .with_user(user_id)
            .with_companies(user.company_ids.clone())
            .with_company(user.company_id)
            .with_access_policy(policy)
    }

    /// An internal user who may edit contacts, with an email and a notification preference;
    /// answers the user and their contact.
    pub(crate) async fn user(
        &self,
        environment: &mut Environment,
        login: &str,
        notification_type: &str,
    ) -> (i64, i64) {
        let internal = XmlReferences::record_id(environment, "base.group_user")
            .await
            .unwrap();
        let contact_creation = XmlReferences::record_id(environment, "base.group_partner_manager")
            .await
            .unwrap();
        let user_id = environment
            .create(
                "res.users",
                vec![
                    FieldValues::new()
                        .with("name", login)
                        .with("login", login)
                        .with("email", format!("{login}@example.com"))
                        .with("notification_type", notification_type)
                        .with("company_id", 1)
                        .with("company_ids", Value::Ids(vec![1]))
                        .with("group_ids", Value::Ids(vec![internal, contact_creation])),
                ],
            )
            .await
            .unwrap()
            .ids()[0];
        let partner_id = environment
            .browse("res.users", vec![user_id])
            .read(environment, &["partner_id"])
            .await
            .unwrap()[0]
            .get("partner_id")
            .and_then(Value::as_integer)
            .unwrap();
        (user_id, partner_id)
    }

    pub(crate) async fn partner(&self, environment: &mut Environment, name: &str) -> i64 {
        environment
            .create(
                "res.partner",
                vec![
                    FieldValues::new()
                        .with("name", name)
                        .with("email", format!("{}@example.com", name.to_lowercase())),
                ],
            )
            .await
            .unwrap()
            .ids()[0]
    }

    /// Records of a model matching a JSON domain, with some fields.
    pub(crate) async fn search(
        &self,
        environment: &mut Environment,
        model: &str,
        domain: Json,
        fields: &[&str],
    ) -> Vec<FieldValues> {
        environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        model,
                        &DomainParser::parse(&domain).unwrap(),
                        fields,
                        &SearchOptions::new().order("id"),
                    )
                    .await
                    .unwrap()
            })
            .await
    }

    /// The messages of a record, oldest first.
    pub(crate) async fn messages(
        &self,
        environment: &mut Environment,
        model: &str,
        res_id: i64,
    ) -> Vec<FieldValues> {
        self.search(
            environment,
            "mail.message",
            json!([["model", "=", model], ["res_id", "=", res_id]]),
            &[
                "id",
                "body",
                "message_type",
                "subtype_id",
                "author_id",
                "tracking_value_ids",
                "partner_ids",
                "mail_activity_type_id",
            ],
        )
        .await
    }

    /// The partners following a record.
    pub(crate) async fn followers(
        &self,
        environment: &mut Environment,
        model: &str,
        res_id: i64,
    ) -> Vec<i64> {
        self.search(
            environment,
            "mail.followers",
            json!([["res_model", "=", model], ["res_id", "=", res_id]]),
            &["partner_id"],
        )
        .await
        .iter()
        .filter_map(|row| row.get("partner_id").and_then(Value::as_integer))
        .collect()
    }

    /// `(partner, type, status, is_read)` of a message's notifications.
    pub(crate) async fn notifications(
        &self,
        environment: &mut Environment,
        message_id: i64,
    ) -> Vec<(i64, String, String, bool)> {
        self.search(
            environment,
            "mail.notification",
            json!([["mail_message_id", "=", message_id]]),
            &[
                "res_partner_id",
                "notification_type",
                "notification_status",
                "is_read",
            ],
        )
        .await
        .iter()
        .map(|row| {
            (
                row.get("res_partner_id")
                    .and_then(Value::as_integer)
                    .unwrap_or_default(),
                row.get("notification_type")
                    .and_then(Value::as_text)
                    .unwrap_or_default()
                    .to_owned(),
                row.get("notification_status")
                    .and_then(Value::as_text)
                    .unwrap_or_default()
                    .to_owned(),
                row.get("is_read") == Some(&Value::Boolean(true)),
            )
        })
        .collect()
    }

    pub(crate) async fn reference(&self, environment: &mut Environment, xml_id: &str) -> i64 {
        XmlReferences::record_id(environment, xml_id).await.unwrap()
    }
}
