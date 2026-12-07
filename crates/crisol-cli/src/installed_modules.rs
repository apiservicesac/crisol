use sqlx::{PgPool, Row};

/// The modules installed in a database, read from `ir.module.module`.
pub(crate) struct InstalledModules;

impl InstalledModules {
    pub(crate) async fn read(pool: &PgPool) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let rows = sqlx::query(
            "SELECT name FROM ir_module_module WHERE state = 'installed' ORDER BY name",
        )
        .fetch_all(pool)
        .await
        .map_err(|error| {
            format!("no Crisol database here, run `crisol module-install` first ({error})")
        })?;
        Ok(rows.iter().map(|row| row.get(0)).collect())
    }
}
