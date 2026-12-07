use std::sync::Arc;

use crisol_orm::{Environment, RegistryBuilder};
use crisol_security::Authenticator;
use sqlx::postgres::PgPoolOptions;

use crate::module_catalog::ModuleCatalog;

/// `crisol user-password admin`: sets a password (read from CRISOL_PASSWORD).
pub(crate) struct UserPasswordCommand;

impl UserPasswordCommand {
    pub(crate) const PASSWORD_VARIABLE: &'static str = "CRISOL_PASSWORD";

    pub(crate) async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        login: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let password = std::env::var(Self::PASSWORD_VARIABLE).map_err(|_| {
            format!(
                "set the password in the {} environment variable",
                Self::PASSWORD_VARIABLE
            )
        })?;
        let registry = Arc::new(RegistryBuilder::build(
            &catalog.modules(),
            &["base".to_owned()],
        )?);
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect(database_url)
            .await?;
        let mut environment = Environment::begin(registry, &pool).await?;
        Authenticator::set_password(&mut environment, login, &password).await?;
        environment.commit().await?;
        println!("password of `{login}` updated");
        Ok(())
    }
}
