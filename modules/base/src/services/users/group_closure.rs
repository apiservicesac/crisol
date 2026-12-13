use crisol_orm::{OrmError, Registry};

use super::RelationTable;
use crate::models::{Group, User};

pub(crate) struct GroupClosure;

impl GroupClosure {
    pub(crate) fn granted_to(registry: &Registry, users: &str) -> Result<String, OrmError> {
        let direct = RelationTable::of(registry, User::NAME, "group_ids")?;
        let implied = RelationTable::of(registry, Group::NAME, "implied_ids")?;
        let (direct_table, direct_user, direct_group) =
            (&direct.table, &direct.column, &direct.comodel_column);
        let (implied_table, implying, implied_group) =
            (&implied.table, &implied.column, &implied.comodel_column);
        Ok(format!(
            "granted(\"id\") AS ( \
                 SELECT direct.{direct_group} FROM {direct_table} direct \
                 WHERE direct.{direct_user} IN ({users}) \
                 UNION SELECT implied.{implied_group} FROM {implied_table} implied \
                 JOIN granted ON implied.{implying} = granted.\"id\")"
        ))
    }
}
