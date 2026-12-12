use crisol_core::BoxFuture;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ModuleMigration, OrmError};
use crisol_security::Grant;

pub struct MarkImportedGrants;

impl MarkImportedGrants {
    const IMPORTED_NOTE: &'static str =
        r"^Imported from \S+ ir\.(model\.access|rule|access)(; inactive: .*)?$";
    const IMPORTED_KIND: &'static str = r"^Imported from \S+ ir\.(model\.access|rule|access)";
    const INACTIVE_REASON: &'static str = r"; inactive: (.*)$";
    const INACTIVE_PREFIX: &'static str = "Inactive: ";
    const MODEL_ACCESS_KIND: &'static str = "model.access";
    const RULE_KIND: &'static str = "rule";
    const MODEL_ACCESS: &'static str = "model_access";
    const RECORD_RULE: &'static str = "record_rule";
    const ACCESS: &'static str = "access";

    async fn mark(environment: &mut Environment) -> Result<(), OrmError> {
        let table = SqlIdentifier::quote(Grant::TABLE)?;
        let note = SqlIdentifier::quote("note")?;
        let imported_from = SqlIdentifier::quote("imported_from")?;
        let mut parameters = SqlParameters::new();
        let kind = parameters.push_text(Self::IMPORTED_KIND);
        let model_access_kind = parameters.push_text(Self::MODEL_ACCESS_KIND);
        let model_access = parameters.push_text(Self::MODEL_ACCESS);
        let rule_kind = parameters.push_text(Self::RULE_KIND);
        let record_rule = parameters.push_text(Self::RECORD_RULE);
        let access = parameters.push_text(Self::ACCESS);
        let reason = parameters.push_text(Self::INACTIVE_REASON);
        let prefix = parameters.push_text(Self::INACTIVE_PREFIX);
        let imported = parameters.push_text(Self::IMPORTED_NOTE);
        let sql = format!(
            "UPDATE {table} SET \
                 {imported_from} = CASE substring({note} from {kind}) \
                     WHEN {model_access_kind} THEN {model_access} \
                     WHEN {rule_kind} THEN {record_rule} \
                     ELSE {access} END, \
                 {note} = {prefix} || substring({note} from {reason}) \
             WHERE {note} ~ {imported}"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }
}

impl ModuleMigration for MarkImportedGrants {
    fn version(&self) -> &str {
        "0.3.0"
    }

    fn post<'a>(&'a self, environment: &'a mut Environment) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::mark(environment))
    }
}
