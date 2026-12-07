use std::sync::Arc;

use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_orm::{Environment, SearchOptions};
use crisol_security::{PermissionEngine, PermissionPolicy, UserContextLoader};
use crisol_testkit::TestDatabase;
use serde_json::json;

use super::PartnerReviewModule;

/// A database with `base` (and a test module adding a named permission to
/// contacts) installed, users and groups made on demand, and
/// one permission engine shared by every environment, as in the server.
pub(crate) struct PermissionFixture {
    pub database: TestDatabase,
    pub engine: Arc<PermissionEngine>,
}

impl PermissionFixture {
    const TEMPLATE: &'static str = "base_partner_review";

    pub(crate) async fn create(name: &str) -> Self {
        let database = TestDatabase::installed_from_template(
            Self::TEMPLATE,
            name,
            &[&BaseModule, &PartnerReviewModule],
            &[BaseModule::NAME, PartnerReviewModule::NAME],
        )
        .await;
        Self {
            database,
            engine: PermissionEngine::new(),
        }
    }

    /// An environment without policy: the superuser.
    pub(crate) async fn superuser(&self) -> Environment {
        self.database
            .environment()
            .await
            .with_companies(vec![1])
            .with_company(1)
    }

    /// An environment of the user with their permission policy.
    pub(crate) async fn as_user(&self, user_id: i64) -> Environment {
        let (environment, _) = self.with_policy(user_id).await;
        environment
    }

    pub(crate) async fn with_policy(&self, user_id: i64) -> (Environment, Arc<PermissionPolicy>) {
        let mut environment = self.database.environment().await;
        let user = UserContextLoader::load(&mut environment, user_id)
            .await
            .unwrap();
        let policy = self.engine.policy(&mut environment, &user).await.unwrap();
        let environment = environment
            .with_user(user_id)
            .with_companies(user.company_ids.clone())
            .with_company(user.company_id)
            .with_access_policy(policy.clone());
        (environment, policy)
    }

    /// The id of a record by external identifier (`base.group_user`).
    pub(crate) async fn reference(&self, environment: &mut Environment, xml_id: &str) -> i64 {
        let (module, name) = xml_id.split_once('.').unwrap();
        let domain = Domain::condition("module", DomainOperator::Equal, json!(module)).and(
            Domain::condition("name", DomainOperator::Equal, json!(name)),
        );
        let rows = environment
            .search_read("ir.model.data", &domain, &["res_id"], &SearchOptions::new())
            .await
            .unwrap();
        rows[0].get("res_id").and_then(Value::as_integer).unwrap()
    }

    /// A user with the given groups (external identifiers or ids).
    pub(crate) async fn user(
        &self,
        environment: &mut Environment,
        login: &str,
        group_ids: Vec<i64>,
    ) -> i64 {
        environment
            .create(
                "res.users",
                vec![
                    FieldValues::new()
                        .with("name", login)
                        .with("login", login)
                        .with("company_id", 1)
                        .with("company_ids", Value::Ids(vec![1]))
                        .with("group_ids", Value::Ids(group_ids)),
                ],
            )
            .await
            .unwrap()
            .ids()[0]
    }

    pub(crate) async fn group(&self, environment: &mut Environment, name: &str) -> i64 {
        environment
            .create("res.groups", vec![FieldValues::new().with("name", name)])
            .await
            .unwrap()
            .ids()[0]
    }

    pub(crate) async fn grant(&self, environment: &mut Environment, values: FieldValues) -> i64 {
        let values = values.with("name", "test permission");
        environment
            .create("crisol.grant", vec![values])
            .await
            .unwrap()
            .ids()[0]
    }

    pub(crate) async fn partners(
        &self,
        environment: &mut Environment,
        cities: &[&str],
    ) -> Vec<i64> {
        let rows = cities
            .iter()
            .map(|city| {
                FieldValues::new()
                    .with("name", format!("Partner {city}"))
                    .with("city", *city)
            })
            .collect();
        environment
            .create("res.partner", rows)
            .await
            .unwrap()
            .ids()
            .to_vec()
    }

    /// Ids of the partners the environment's user can search.
    pub(crate) async fn visible_partners(
        &self,
        environment: &mut Environment,
        ids: &[i64],
    ) -> Vec<i64> {
        let domain = Domain::condition("id", DomainOperator::In, json!(ids));
        let mut found = environment
            .search("res.partner", &domain, &SearchOptions::new())
            .await
            .unwrap()
            .ids()
            .to_vec();
        found.sort();
        found
    }
}
