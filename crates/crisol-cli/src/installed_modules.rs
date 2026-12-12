use crisol_orm::ModuleState;
use sqlx::{PgPool, Row};

pub(crate) struct InstalledModules;

impl InstalledModules {
    pub(crate) async fn read(pool: &PgPool) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let rows = sqlx::query("SELECT name FROM ir_module_module WHERE state = $1 ORDER BY name")
            .bind(ModuleState::Installed.code())
            .fetch_all(pool)
            .await
            .map_err(|error| {
                format!("no Crisol database here, run `crisol module-install` first ({error})")
            })?;
        Ok(rows.iter().map(|row| row.get(0)).collect())
    }
}
