use chrono::{DateTime, Duration, Utc};
use crisol_core::{CodeTerm, CrisolError, Value};
use crisol_orm::{Environment, OrmError};
use crisol_security::UserContextLoader;
use serde_json::{Value as Json, json};

use crate::models::Group;

/// How long the current user's API keys may live (Odoo's
/// `_selection_duration` and `_check_expiration_date`): administrators
/// choose freely, a persistent key included; other users up to the longest
/// `api_key_duration` of their groups, one day when none sets it.
pub struct ApiKeyDuration;

impl ApiKeyDuration {
    pub const SYSTEM_GROUP: &'static str = "base.group_system";
    /// Days and label of each duration offered; labels are server messages,
    /// translated when the options are served.
    pub const DURATIONS: [(&'static str, CodeTerm); 6] = [
        ("1", CodeTerm::new("base", "1 Day", file!())),
        ("7", CodeTerm::new("base", "1 Week", file!())),
        ("30", CodeTerm::new("base", "1 Month", file!())),
        ("90", CodeTerm::new("base", "3 Months", file!())),
        ("180", CodeTerm::new("base", "6 Months", file!())),
        ("365", CodeTerm::new("base", "1 Year", file!())),
    ];
    pub const PERSISTENT: (&'static str, CodeTerm) =
        ("0", CodeTerm::new("base", "Persistent Key", file!()));
    pub const CUSTOM: (&'static str, CodeTerm) =
        ("-1", CodeTerm::new("base", "Custom Date", file!()));
    pub const DEFAULT_MAX_DAYS: f64 = 1.0;
    pub const EXPIRATION_REQUIRED: CodeTerm =
        CodeTerm::new("base", "The API key must have an expiration date", file!());
    pub const TOO_LONG: CodeTerm = CodeTerm::new(
        "base",
        "The API key duration exceeds the maximum your groups allow.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 10] = [
        Self::EXPIRATION_REQUIRED,
        Self::TOO_LONG,
        Self::DURATIONS[0].1,
        Self::DURATIONS[1].1,
        Self::DURATIONS[2].1,
        Self::DURATIONS[3].1,
        Self::DURATIONS[4].1,
        Self::DURATIONS[5].1,
        Self::PERSISTENT.1,
        Self::CUSTOM.1,
    ];

    /// The longest duration in days, `None` for administrators (no limit).
    pub async fn max_days(environment: &mut Environment) -> Result<Option<f64>, OrmError> {
        let user_id = environment.user_id().unwrap_or_default();
        environment.enter_sudo();
        let limit = Self::read_limit(environment, user_id).await;
        environment.leave_sudo();
        limit
    }

    /// The durations the user may choose, `[[days, label], ...]`.
    pub async fn options(environment: &mut Environment) -> Result<Json, OrmError> {
        let max_days = Self::max_days(environment).await?;
        let mut options: Vec<(&str, CodeTerm)> = Self::DURATIONS
            .into_iter()
            .filter(|(days, _)| {
                max_days.is_none_or(|max| days.parse::<f64>().is_ok_and(|days| days <= max))
            })
            .collect();
        if max_days.is_none() {
            options.push(Self::PERSISTENT);
        }
        options.push(Self::CUSTOM);
        Ok(Json::Array(
            options
                .into_iter()
                .map(|(days, label)| json!([days, label.source]))
                .collect(),
        ))
    }

    /// Fails when a key of the user may not expire then.
    pub async fn check(
        environment: &mut Environment,
        expiration: Option<DateTime<Utc>>,
    ) -> Result<(), OrmError> {
        let Some(max_days) = Self::max_days(environment).await? else {
            return Ok(());
        };
        let refused =
            |term: CodeTerm| OrmError::Core(CrisolError::Validation(term.source.to_owned()));
        let expiration = expiration.ok_or_else(|| refused(Self::EXPIRATION_REQUIRED))?;
        let latest = Utc::now() + Duration::seconds((max_days * 86_400.0) as i64);
        if expiration > latest {
            return Err(refused(Self::TOO_LONG));
        }
        Ok(())
    }

    async fn read_limit(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<Option<f64>, OrmError> {
        let context = UserContextLoader::load(environment, user_id)
            .await
            .map_err(|error| OrmError::Core(CrisolError::Validation(error.to_string())))?;
        if context.has_group(Self::SYSTEM_GROUP) {
            return Ok(None);
        }
        let groups = environment
            .browse(Group::NAME, context.group_ids.clone())
            .read(environment, &["api_key_duration"])
            .await?;
        let longest = groups
            .iter()
            .filter_map(|group| match group.get("api_key_duration") {
                Some(Value::Float(days)) => Some(*days),
                _ => None,
            })
            .fold(0.0_f64, f64::max);
        Ok(Some(if longest > 0.0 {
            longest
        } else {
            Self::DEFAULT_MAX_DAYS
        }))
    }
}
