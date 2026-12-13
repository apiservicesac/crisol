use std::sync::Arc;

use crisol_core::Domain;
use crisol_loader::ModuleInstaller;
use crisol_module_base::models::User;
use crisol_orm::{Environment, Module, Registry, RegistryBuilder, SearchOptions};
use crisol_security::{PermissionEngine, UserContext, UserContextLoader};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Executor};

use crate::bench::{BenchModule, BenchOptions, BenchReference, BenchRun};
use crate::module_catalog::ModuleCatalog;

pub(crate) struct BenchCommand;

impl BenchCommand {
    pub(crate) const DATABASE: &'static str = "crisol_bench";

    pub(crate) async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        options: BenchOptions,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let records = options.records;
        let pool = Self::fresh_database(database_url).await?;
        let mut modules: Vec<&dyn Module> = catalog.modules();
        modules.push(&BenchModule);
        let mut requested = options.modules.clone();
        requested.push(BenchModule::NAME.to_owned());
        let registry = Arc::new(RegistryBuilder::build(&modules, &requested)?);
        let mut environment = Environment::begin(registry.clone(), &pool).await?;
        ModuleInstaller::install(&mut environment, &modules).await?;
        environment.commit().await?;
        let engine = PermissionEngine::new();
        let user = match &options.user {
            Some(login) => Some(Self::user(&registry, &pool, login).await?),
            None => None,
        };
        println!(
            "crisol bench: {records} contacts, {} orders x {} lines, modules {}, as {}\n",
            records / 100,
            BenchRun::LINES_PER_ORDER,
            registry.module_order().join(", "),
            options.user.as_deref().unwrap_or("the superuser")
        );
        let mut run = BenchRun {
            registry,
            pool: &pool,
            engine,
            user,
            records,
            steps: Vec::new(),
        };
        let created = run.create_contacts().await?;
        run.browse_contacts(&created).await?;
        run.write_contacts(&created).await?;
        run.orders(&created).await?;
        let steps = run.steps;
        if let Some(reference) = &options.reference {
            BenchReference::load(reference)?.check(records, &options.modules, &steps)?;
            println!("\nquery budgets of {}: ok", reference.display());
        }
        Ok(())
    }

    async fn user(
        registry: &Arc<Registry>,
        pool: &PgPool,
        login: &str,
    ) -> Result<UserContext, Box<dyn std::error::Error>> {
        let mut environment = Environment::begin(registry.clone(), pool).await?;
        let found = environment
            .search(
                User::NAME,
                &Domain::equal("login", serde_json::json!(login)),
                &SearchOptions::new().limit(1),
            )
            .await?;
        let user_id = *found
            .ids()
            .first()
            .ok_or_else(|| format!("no user with the login `{login}`"))?;
        let user = UserContextLoader::load(&mut environment, user_id).await?;
        environment.rollback().await?;
        Ok(user)
    }

    async fn fresh_database(database_url: &str) -> Result<PgPool, Box<dyn std::error::Error>> {
        let admin = PgPoolOptions::new()
            .max_connections(1)
            .connect(database_url)
            .await?;
        admin
            .execute(AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS {} WITH (FORCE)",
                Self::DATABASE
            )))
            .await?;
        admin
            .execute(AssertSqlSafe(format!("CREATE DATABASE {}", Self::DATABASE)))
            .await?;
        let (server, _) = database_url
            .rsplit_once('/')
            .ok_or("invalid database url")?;
        Ok(PgPoolOptions::new()
            .max_connections(2)
            .connect(&format!("{server}/{}", Self::DATABASE))
            .await?)
    }
}
