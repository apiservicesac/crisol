use crisol_loader::InstalledModule;
use crisol_orm::ModuleState;
use crisol_orm::sql::SqlIdentifier;
use sqlx::{AssertSqlSafe, PgPool, Row};

pub(crate) struct InstalledModules;

impl InstalledModules {
    pub(crate) async fn read(pool: &PgPool) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let [name, state] =
            SqlIdentifier::quote_all([InstalledModule::FIELD_NAME, InstalledModule::FIELD_STATE])?;
        let rows = sqlx::query(AssertSqlSafe(format!(
            "SELECT {name} FROM {} WHERE {state} = $1 ORDER BY {name}",
            SqlIdentifier::quote(InstalledModule::TABLE)?
        )))
        .bind(ModuleState::Installed.code())
        .fetch_all(pool)
        .await
        .map_err(|error| {
            format!("no Crisol database here, run `crisol module-install` first ({error})")
        })?;
        Ok(rows.iter().map(|row| row.get(0)).collect())
    }
}
