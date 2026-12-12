use crisol_orm::OrmError;
use crisol_orm::sql::SqlIdentifier;

use crate::SecuritySchema;

pub(crate) struct GroupClosure;

impl GroupClosure {
    pub(crate) fn granted_to(users: &str) -> Result<String, OrmError> {
        let user_groups = SqlIdentifier::quote(SecuritySchema::USER_GROUPS)?;
        let implied_groups = SqlIdentifier::quote(SecuritySchema::IMPLIED_GROUPS)?;
        Ok(format!(
            "granted(\"id\") AS ( \
                 SELECT direct.\"gid\" FROM {user_groups} direct WHERE direct.\"uid\" IN ({users}) \
                 UNION SELECT implied.\"hid\" FROM {implied_groups} implied \
                 JOIN granted ON implied.\"gid\" = granted.\"id\")"
        ))
    }
}
