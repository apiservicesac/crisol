use crisol_core::{CodeTerm, Domain, ExternalIdentifier, FieldValues, UserMessage, Value};
use crisol_module_auth_signup::services::SignupInvitations;
use crisol_module_base::models::{Partner, User};
use crisol_module_base::services::{ActionResponse, DisplayNotification, GroupImplication};
use crisol_module_mail::services::EmailNormalizer;
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use crate::PortalModule;

struct PartnerAccount {
    id: i64,
    name: String,
    email: Option<String>,
    company: Option<i64>,
    users: Vec<UserAccount>,
}

struct UserAccount {
    id: i64,
    active: bool,
    internal: bool,
    portal: bool,
}

pub struct PortalAccounts;

impl PortalAccounts {
    pub const PORTAL_GROUP: ExternalIdentifier =
        ExternalIdentifier::from_static("base.group_portal");
    pub const INTERNAL_GROUP: ExternalIdentifier =
        ExternalIdentifier::from_static("base.group_user");
    pub const MAIN_COMPANY: ExternalIdentifier =
        ExternalIdentifier::from_static("base.main_company");

    pub const NO_EMAIL: CodeTerm = CodeTerm::new(
        PortalModule::NAME,
        "The contact %s has no valid email address.",
        file!(),
    );
    pub const INTERNAL: CodeTerm = CodeTerm::new(
        PortalModule::NAME,
        "The contact %s is already an internal user.",
        file!(),
    );
    pub const LOGIN_TAKEN: CodeTerm = CodeTerm::new(
        PortalModule::NAME,
        "Another user already signs in with %s.",
        file!(),
    );
    pub const REVOKED: CodeTerm = CodeTerm::new(
        PortalModule::NAME,
        "The portal access was revoked.",
        file!(),
    );
    pub const NOTHING_TO_INVITE: CodeTerm = CodeTerm::new(
        PortalModule::NAME,
        "None of these contacts has portal access yet.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 5] = [
        Self::NO_EMAIL,
        Self::INTERNAL,
        Self::LOGIN_TAKEN,
        Self::REVOKED,
        Self::NOTHING_TO_INVITE,
    ];

    pub async fn grant(environment: &mut Environment, partners: &[i64]) -> Result<Json, OrmError> {
        let accounts = Self::accounts(environment, partners).await?;
        let mut invited = Vec::new();
        for account in &accounts {
            let Some(email) = account.email.clone() else {
                return Err(environment
                    .user_error(UserMessage::new(Self::NO_EMAIL).argument(account.name.clone())));
            };
            if account
                .users
                .iter()
                .any(|user| user.active && user.internal)
            {
                return Err(environment
                    .user_error(UserMessage::new(Self::INTERNAL).argument(account.name.clone())));
            }
            if let Some(user) = account.users.iter().find(|user| user.portal) {
                if !user.active {
                    Self::reactivate(environment, user.id).await?;
                    invited.push(user.id);
                }
                continue;
            }
            invited.push(Self::create_user(environment, account, &email).await?);
        }
        if invited.is_empty() {
            return Ok(ActionResponse::CloseWindow.into());
        }
        SignupInvitations::send(environment, &invited).await
    }

    pub async fn revoke(environment: &mut Environment, partners: &[i64]) -> Result<Json, OrmError> {
        let accounts = Self::accounts(environment, partners).await?;
        let users: Vec<i64> = accounts
            .iter()
            .flat_map(|account| account.users.iter())
            .filter(|user| user.portal && !user.internal && user.active)
            .map(|user| user.id)
            .collect();
        if !users.is_empty() {
            environment
                .as_superuser(async |environment| {
                    environment
                        .browse(User::NAME, users)
                        .write(environment, FieldValues::new().with("active", false))
                        .await
                })
                .await?;
        }
        Ok(ActionResponse::Notification(DisplayNotification::success(
            environment.translate(&Self::REVOKED),
        ))
        .into())
    }

    pub async fn invite_again(
        environment: &mut Environment,
        partners: &[i64],
    ) -> Result<Json, OrmError> {
        let accounts = Self::accounts(environment, partners).await?;
        let users: Vec<i64> = accounts
            .iter()
            .flat_map(|account| account.users.iter())
            .filter(|user| user.portal && !user.internal && user.active)
            .map(|user| user.id)
            .collect();
        if users.is_empty() {
            return Err(environment.user_error(Self::NOTHING_TO_INVITE));
        }
        SignupInvitations::send(environment, &users).await
    }

    async fn accounts(
        environment: &mut Environment,
        partners: &[i64],
    ) -> Result<Vec<PartnerAccount>, OrmError> {
        environment
            .as_superuser(async |environment| {
                let internal = environment.reference(&Self::INTERNAL_GROUP).await?;
                let portal = environment.reference(&Self::PORTAL_GROUP).await?;
                let rows = environment
                    .browse(Partner::NAME, partners.to_vec())
                    .read(environment, &["name", "email", "company_id"])
                    .await?;
                let mut accounts = Vec::new();
                for row in rows {
                    let id = row
                        .get("id")
                        .and_then(Value::as_integer)
                        .unwrap_or_default();
                    let users = environment
                        .search_read(
                            User::NAME,
                            &Domain::equal("partner_id", json!(id))
                                .and(Domain::is_in("active", json!([true, false]))),
                            &["active", "group_ids"],
                            &SearchOptions::new(),
                        )
                        .await?;
                    let mut accounts_of_partner = Vec::new();
                    for user in users {
                        let groups = match user.get("group_ids") {
                            Some(Value::Ids(ids)) => ids.clone(),
                            _ => Vec::new(),
                        };
                        let all = GroupImplication::all_implied(environment, &groups).await?;
                        accounts_of_partner.push(UserAccount {
                            id: user
                                .get("id")
                                .and_then(Value::as_integer)
                                .unwrap_or_default(),
                            active: user.get("active") == Some(&Value::Boolean(true)),
                            internal: all.contains(&internal),
                            portal: all.contains(&portal),
                        });
                    }
                    accounts.push(PartnerAccount {
                        id,
                        name: row
                            .get("name")
                            .and_then(Value::as_text)
                            .unwrap_or_default()
                            .to_owned(),
                        email: row
                            .get("email")
                            .and_then(Value::as_text)
                            .and_then(EmailNormalizer::normalize),
                        company: row.get("company_id").and_then(Value::as_integer),
                        users: accounts_of_partner,
                    });
                }
                Ok(accounts)
            })
            .await
    }

    async fn reactivate(environment: &mut Environment, user: i64) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                environment
                    .browse(User::NAME, vec![user])
                    .write(environment, FieldValues::new().with("active", true))
                    .await
            })
            .await
    }

    async fn create_user(
        environment: &mut Environment,
        account: &PartnerAccount,
        email: &str,
    ) -> Result<i64, OrmError> {
        let taken = environment
            .as_superuser(async |environment| {
                environment
                    .search_count(
                        User::NAME,
                        &Domain::equal("login", json!(email))
                            .and(Domain::is_in("active", json!([true, false]))),
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await?;
        if taken > 0 {
            return Err(environment.user_error(UserMessage::new(Self::LOGIN_TAKEN).argument(email)));
        }
        environment
            .as_superuser(async |environment| {
                let portal = environment.reference(&Self::PORTAL_GROUP).await?;
                let company = match account.company {
                    Some(company) => company,
                    None => environment.reference(&Self::MAIN_COMPANY).await?,
                };
                let created = environment
                    .create(
                        User::NAME,
                        vec![
                            FieldValues::new()
                                .with("name", account.name.as_str())
                                .with("login", email)
                                .with("partner_id", account.id)
                                .with("group_ids", Value::Ids(vec![portal]))
                                .with("company_id", company)
                                .with("company_ids", Value::Ids(vec![company])),
                        ],
                    )
                    .await?;
                Ok(created.ids()[0])
            })
            .await
    }
}
