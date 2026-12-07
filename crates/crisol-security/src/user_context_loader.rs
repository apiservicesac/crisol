use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError};
use sqlx::Row;

use crate::{SecurityError, UserContext};

/// Builds the `UserContext` of a user: profile, companies and the closure of
/// their groups through `implied_ids`, in one recursive query.
pub struct UserContextLoader;

impl UserContextLoader {
    pub const USER_MODEL: &'static str = "res.users";
    /// The language of users whose contact has none.
    pub const DEFAULT_LANGUAGE: &'static str = "en_US";

    pub async fn load(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<UserContext, SecurityError> {
        let fields = [
            "name",
            "login",
            "lang",
            "tz",
            "active",
            "company_id",
            "company_ids",
        ];
        let users = environment
            .browse(Self::USER_MODEL, vec![user_id])
            .read(environment, &fields)
            .await?;
        let user = users.first().ok_or(SecurityError::NotAuthenticated)?;
        if user.get("active") != Some(&Value::Boolean(true)) {
            return Err(SecurityError::NotAuthenticated);
        }
        let text = |field: &str| {
            user.get(field)
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned()
        };
        let mut company_id = user
            .get("company_id")
            .and_then(Value::as_integer)
            .unwrap_or_default();
        let mut company_ids = match user.get("company_ids") {
            Some(Value::Ids(ids)) => ids.clone(),
            _ => Vec::new(),
        };
        match company_ids.first() {
            None => company_ids.push(company_id),
            Some(first) if !company_ids.contains(&company_id) => company_id = *first,
            Some(_) => {}
        }
        let (group_ids, group_xml_ids) = Self::groups(environment, user_id).await?;
        Ok(UserContext {
            user_id,
            name: text("name"),
            login: text("login"),
            lang: Some(text("lang"))
                .filter(|lang| !lang.is_empty())
                .unwrap_or_else(|| Self::DEFAULT_LANGUAGE.to_owned()),
            tz: Some(text("tz")).filter(|tz| !tz.is_empty()),
            session_id: None,
            company_id,
            company_ids,
            group_ids,
            group_xml_ids,
        })
    }

    async fn groups(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<(Vec<i64>, Vec<String>), OrmError> {
        let mut parameters = SqlParameters::new();
        let user = parameters.push_value(&FieldKind::Integer, &Value::Integer(user_id))?;
        let sql = format!(
            "WITH RECURSIVE granted(id) AS ( \
                 SELECT gid FROM res_groups_users_rel WHERE uid = {user} \
                 UNION SELECT implied.hid FROM res_groups_implied_rel implied JOIN granted ON implied.gid = granted.id) \
             SELECT granted.id, data.module || '.' || data.name FROM granted \
             LEFT JOIN ir_model_data data ON data.model = 'res.groups' AND data.res_id = granted.id \
             ORDER BY granted.id"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut ids = Vec::with_capacity(rows.len());
        let mut xml_ids = Vec::new();
        for row in &rows {
            ids.push(row.try_get::<i64, _>(0)?);
            if let Some(xml_id) = row.try_get::<Option<String>, _>(1)? {
                xml_ids.push(xml_id);
            }
        }
        Ok((ids, xml_ids))
    }
}
