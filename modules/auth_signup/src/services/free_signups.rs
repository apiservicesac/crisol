use crisol_core::{CodeTerm, Domain, ExternalIdentifier, FieldValues, Value};
use crisol_module_base::models::User;
use crisol_module_mail::services::EmailNormalizer;
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_security::Authenticator;
use serde_json::json;

use crate::AuthSignupModule;

pub struct FreeSignups;

impl FreeSignups {
    pub const MINIMUM_PASSWORD: usize = 8;
    pub const PORTAL_GROUP: ExternalIdentifier =
        ExternalIdentifier::from_static("base.group_portal");
    pub const MAIN_COMPANY: ExternalIdentifier =
        ExternalIdentifier::from_static("base.main_company");
    pub const NO_NAME: CodeTerm =
        CodeTerm::new(AuthSignupModule::NAME, "Write your name.", file!());
    pub const INVALID_EMAIL: CodeTerm = CodeTerm::new(
        AuthSignupModule::NAME,
        "Write a valid email address.",
        file!(),
    );
    pub const TAKEN: CodeTerm = CodeTerm::new(
        AuthSignupModule::NAME,
        "Another user is already registered using this email address.",
        file!(),
    );
    pub const SHORT_PASSWORD: CodeTerm = CodeTerm::new(
        AuthSignupModule::NAME,
        "The password needs at least 8 characters.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 4] = [
        Self::NO_NAME,
        Self::INVALID_EMAIL,
        Self::TAKEN,
        Self::SHORT_PASSWORD,
    ];

    pub async fn create(
        environment: &mut Environment,
        name: &str,
        login: &str,
        password: &str,
    ) -> Result<i64, OrmError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(environment.user_error(Self::NO_NAME));
        }
        let Some(email) = EmailNormalizer::normalize(login) else {
            return Err(environment.user_error(Self::INVALID_EMAIL));
        };
        if password.chars().count() < Self::MINIMUM_PASSWORD {
            return Err(environment.user_error(Self::SHORT_PASSWORD));
        }
        environment
            .as_superuser(async |environment| {
                let taken = environment
                    .search_count(
                        User::NAME,
                        &Domain::equal("login", json!(email))
                            .and(Domain::is_in("active", json!([true, false]))),
                        &SearchOptions::new(),
                    )
                    .await?;
                if taken > 0 {
                    return Err(environment.user_error(Self::TAKEN));
                }
                let portal = environment.reference(&Self::PORTAL_GROUP).await?;
                let company = environment.reference(&Self::MAIN_COMPANY).await?;
                let user_id = environment
                    .create(
                        User::NAME,
                        vec![
                            FieldValues::new()
                                .with("name", name)
                                .with("login", email.as_str())
                                .with("email", email.as_str())
                                .with("group_ids", Value::Ids(vec![portal]))
                                .with("company_id", company)
                                .with("company_ids", Value::Ids(vec![company])),
                        ],
                    )
                    .await?
                    .ids()[0];
                Authenticator::set_password(environment, &email, password).await?;
                Ok(user_id)
            })
            .await
    }
}
