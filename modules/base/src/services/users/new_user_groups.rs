use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_orm::{DefaultsProvider, Environment, OrmError};

use crate::models::User;
use crate::services::{GroupImplication, XmlReferences};

/// The groups of a new user when none are given, as Odoo's
/// `res.users._default_groups`: Internal User, plus the groups that
/// "Default access for new users" (`base.default_user_group`, edited from
/// Settings ▸ Permissions) implies.
pub struct NewUserGroups;

impl NewUserGroups {
    pub const INTERNAL_USER: &'static str = "base.group_user";
    pub const DEFAULT_GROUP: &'static str = "base.default_user_group";

    async fn groups(environment: &mut Environment) -> Result<FieldValues, OrmError> {
        let mut group_ids = Vec::new();
        if let Ok(internal) = XmlReferences::record_id(environment, Self::INTERNAL_USER).await {
            group_ids.push(internal);
        }
        if let Ok(default_group) = XmlReferences::record_id(environment, Self::DEFAULT_GROUP).await
        {
            let implied = GroupImplication::all_implied(environment, &[default_group]).await?;
            group_ids.extend(implied.into_iter().filter(|id| *id != default_group));
        }
        group_ids.sort_unstable();
        group_ids.dedup();
        if group_ids.is_empty() {
            return Ok(FieldValues::new());
        }
        Ok(FieldValues::new().with("group_ids", Value::Ids(group_ids)))
    }
}

impl DefaultsProvider for NewUserGroups {
    fn defaults<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<FieldValues, OrmError>> {
        Box::pin(async move {
            if model != User::NAME {
                return Ok(FieldValues::new());
            }
            Self::groups(environment).await
        })
    }
}
