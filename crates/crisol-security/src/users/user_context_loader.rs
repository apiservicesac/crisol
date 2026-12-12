use crisol_core::{ExternalIdentifier, FieldKind, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ExternalIdentifierRecord, ModelSchema, OrmError};
use sqlx::Row;

use crate::{GroupClosure, SecurityError, UserContext};

pub struct UserContextLoader;

impl UserContextLoader {
    pub const USER_MODEL: &'static str = "res.users";
    pub const GROUP_MODEL: &'static str = "res.groups";
    pub(crate) const DEFAULT_LANGUAGE: &'static str = "en_US";

    pub async fn load(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<UserContext, SecurityError> {
        let fields = [
            "name",
            "login",
            "lang",
            "tz",
            ModelSchema::ACTIVE,
            "company_id",
            "company_ids",
        ];
        let users = environment
            .browse(Self::USER_MODEL, vec![user_id])
            .read(environment, &fields)
            .await?;
        let user = users.first().ok_or(SecurityError::NotAuthenticated)?;
        if user.get(ModelSchema::ACTIVE) != Some(&Value::Boolean(true)) {
            return Err(SecurityError::NotAuthenticated);
        }
        let text = |field: &str| {
            user.get(field)
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned()
        };
        let (company_id, company_ids) = UserContext::settled_companies(
            user.get("company_id")
                .and_then(Value::as_integer)
                .unwrap_or_default(),
            match user.get("company_ids") {
                Some(Value::Ids(ids)) => ids.clone(),
                _ => Vec::new(),
            },
        );
        let (group_ids, group_xml_ids) = Self::groups(environment, user_id).await?;
        Ok(UserContext {
            user_id,
            name: text("name"),
            login: text("login"),
            language: Some(text("lang"))
                .filter(|language| !language.is_empty())
                .unwrap_or_else(|| Self::DEFAULT_LANGUAGE.to_owned()),
            timezone: Some(text("tz")).filter(|timezone| !timezone.is_empty()),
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
    ) -> Result<(Vec<i64>, Vec<ExternalIdentifier>), OrmError> {
        let mut parameters = SqlParameters::new();
        let user = parameters.push_value(&FieldKind::Integer, &Value::Integer(user_id))?;
        let group_model = parameters.push_text(Self::GROUP_MODEL);
        let granted = GroupClosure::granted_to(&user)?;
        let external_identifiers = SqlIdentifier::quote(ExternalIdentifierRecord::TABLE)?;
        let sql = format!(
            "WITH RECURSIVE {granted} \
             SELECT granted.id, data.module, data.name FROM granted \
             LEFT JOIN {external_identifiers} data ON data.model = {group_model} AND data.res_id = granted.id \
             ORDER BY granted.id"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut ids = Vec::with_capacity(rows.len());
        let mut xml_ids = Vec::new();
        for row in &rows {
            ids.push(row.try_get::<i64, _>(0)?);
            if let Some(module) = row.try_get::<Option<String>, _>(1)? {
                xml_ids.push(ExternalIdentifier::new(
                    module,
                    row.try_get::<String, _>(2)?,
                ));
            }
        }
        Ok((ids, xml_ids))
    }
}
