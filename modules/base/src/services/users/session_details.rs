use crisol_core::{BoxFuture, Domain, ServerDateFormat, Value};
use crisol_loader::Language;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_security::{SessionInfoProvider, UserContext};
use serde_json::{Map, Value as Json, json};
use sqlx::Row;

pub struct SessionDetails;

impl SessionDetails {
    async fn describe(
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<Map<String, Json>, OrmError> {
        let allowed = Self::allowed_companies(environment, user).await?;
        let company = |id: i64| {
            allowed
                .iter()
                .find(|company| company["id"] == json!(id))
                .cloned()
                .unwrap_or_else(|| json!({ "id": id, "name": "", "parent_id": null }))
        };
        let mut details = Map::new();
        details.insert("company".to_owned(), company(user.company_id));
        details.insert("companies".to_owned(), Json::Array(allowed.clone()));
        details.insert("active_company_ids".to_owned(), json!(user.company_ids));
        details.insert(
            "lang_parameters".to_owned(),
            Self::language_formats(environment, &user.language).await?,
        );
        Ok(details)
    }

    async fn allowed_companies(
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<Vec<Json>, OrmError> {
        let mut parameters = SqlParameters::new();
        let user_id = parameters.push_integer(user.user_id);
        let sql = format!(
            "SELECT company.id, partner.name, company.parent_id \
             FROM res_company company \
             JOIN res_company_users_rel allowed ON allowed.company_id = company.id \
             JOIN res_partner partner ON partner.id = company.partner_id \
             WHERE allowed.user_id = {user_id} AND company.active \
             ORDER BY company.sequence, partner.name, company.id"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        rows.iter()
            .map(|row| {
                Ok(json!({
                    "id": row.try_get::<i64, _>(0)?,
                    "name": row.try_get::<String, _>(1)?,
                    "parent_id": row.try_get::<Option<i64>, _>(2)?,
                }))
            })
            .collect()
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
