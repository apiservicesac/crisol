use chrono::{DateTime, Utc};
use crisol_core::{CodeTerm, CrisolError, Value};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use crisol_security::{ApiKeyAuthenticator, UserContextLoader};
use serde_json::{Value as Json, json};

use crate::models::{ApiKeyExpiration, ApiKeyShow};
use crate::services::{ApiKeyDuration, IdentityCheck};

/// `res.users.apikeys.description`: the New API Key dialog of the user's
/// preferences, Odoo 19's: a description and a duration (or a custom
/// expiration date) for the key `make_key` generates.
#[model(
    name = "res.users.apikeys.description",
    description = "API Key Description",
    transient
)]
pub struct ApiKeyDescription {
    pub id: i64,
    #[field(string = "Description", help = "What the key is used for", required)]
    pub name: String,
    #[field(
        string = "Duration",
        help = "How long the key works",
        selection = "selection_duration",
        required,
        default = "1"
    )]
    pub duration: String,
    #[field(
        string = "Expiration Date",
        help = "The key stops working after this moment",
        compute = ApiKeyExpiration,
        store,
        readonly = false,
        depends = ["duration", "expiration_date"]
    )]
    pub expiration_date: Option<DateTime<Utc>>,
}

#[methods]
impl ApiKeyDescription {
    pub const INTERNAL_ONLY: CodeTerm =
        CodeTerm::new("base", "Only internal users can create API keys", file!());
    pub const INTERNAL_GROUP: &'static str = "base.group_user";
    pub const MESSAGES: [CodeTerm; 1] = [Self::INTERNAL_ONLY];

    /// The durations the user may choose (Odoo's `_selection_duration`)
    #[api(private)]
    async fn selection_duration(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (records, arguments);
        ApiKeyDuration::options(environment).await
    }

    /// Generate key: after the identity check, creates the key and shows it
    /// once
    #[api(write)]
    async fn make_key(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        if let Some(check) =
            IdentityCheck::require(environment, &records, "make_key", &arguments).await?
        {
            return Ok(check);
        }
        let user_id = environment.user_id().unwrap_or_default();
        Self::ensure_internal(environment, user_id).await?;
        let description = records
            .read(environment, &["name", "expiration_date"])
            .await?
            .into_iter()
            .next()
            .unwrap_or_default();
        let expiration = match description.get("expiration_date") {
            Some(Value::DateTime(moment)) => Some(*moment),
            _ => None,
        };
        ApiKeyDuration::check(environment, expiration).await?;
        let name = description
            .get("name")
            .and_then(Value::as_text)
            .unwrap_or_default();
        let key = ApiKeyAuthenticator::generate(environment, user_id, name, None, expiration)
            .await
            .map_err(|error| OrmError::Core(CrisolError::Validation(error.to_string())))?;
        records.unlink(environment).await?;
        Ok(json!({
            "type": "ir.actions.act_window",
            "res_model": ApiKeyShow::NAME,
            "target": "new",
            "views": [[false, "form"]],
            "context": { "default_key": key },
        }))
    }
}

impl ApiKeyDescription {
    async fn ensure_internal(environment: &mut Environment, user_id: i64) -> Result<(), OrmError> {
        let context = environment
            .as_superuser(async |environment| UserContextLoader::load(environment, user_id).await)
            .await;
        let internal = context.is_ok_and(|context| context.has_group(Self::INTERNAL_GROUP));
        if internal {
            Ok(())
        } else {
            Err(OrmError::Core(CrisolError::Validation(
                Self::INTERNAL_ONLY.source.to_owned(),
            )))
        }
    }
}
