use crisol_core::{BoxFuture, Domain, ServerDateFormat, Value};
use crisol_loader::Language;
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_security::{SessionInfoProvider, UserContext};
use serde_json::{Map, Value as Json, json};

use crate::models::Company;

pub struct SessionDetails;

impl SessionDetails {
    async fn describe(
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<Map<String, Json>, OrmError> {
        let names = environment
            .display_names(Company::NAME, &user.company_ids)
            .await?;
        let company =
            |id: i64| json!({ "id": id, "name": names.get(&id).cloned().unwrap_or_default() });
        let mut details = Map::new();
        details.insert("company".to_owned(), company(user.company_id));
        details.insert(
            "companies".to_owned(),
            Json::Array(user.company_ids.iter().map(|id| company(*id)).collect()),
        );
        details.insert(
            "lang_parameters".to_owned(),
            Self::language_formats(environment, &user.language).await?,
        );
        Ok(details)
    }

    async fn language_formats(
        environment: &mut Environment,
        language: &str,
    ) -> Result<Json, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Language::NAME,
                        &Domain::equal("code", json!(language)),
                        &["date_format", "time_format"],
                        &SearchOptions::new().limit(1),
                    )
                    .await
            })
            .await;
        let row = rows?.into_iter().next().unwrap_or_default();
        let format = |field_name: &str, fallback: &str| {
            row.get(field_name)
                .and_then(Value::as_text)
                .unwrap_or(fallback)
                .to_owned()
        };
        Ok(json!({
            "date_format": format("date_format", ServerDateFormat::LANGUAGE_DATE),
            "time_format": format("time_format", ServerDateFormat::LANGUAGE_TIME),
        }))
    }
}

impl SessionInfoProvider for SessionDetails {
    fn describe<'a>(
        &'a self,
        environment: &'a mut Environment,
        user: &'a UserContext,
    ) -> BoxFuture<'a, Result<Map<String, Json>, OrmError>> {
        Box::pin(Self::describe(environment, user))
    }
}
