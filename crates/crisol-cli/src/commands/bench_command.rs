use std::sync::Arc;
use std::time::Instant;

use crisol_core::{Domain, DomainParser, FieldValues, Value};
use crisol_loader::ModuleInstaller;
use crisol_orm::{Environment, Module, Registry, RegistryBuilder, SearchOptions};
use crisol_security::{PermissionEngine, UserContext, UserContextLoader};
use rust_decimal::Decimal;
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Executor};

use crate::bench::{BenchModule, BenchOptions, BenchReference, BenchStep};
use crate::module_catalog::ModuleCatalog;

/// `crisol bench`: installs the modules on a fresh database and runs the
/// typical ERP operations, printing time and statements per step. The
/// contact steps run as `--user` with their permissions (with `mail`, the
/// chatter and tracking run as in production); the order steps run as the
/// superuser, as the benchmark models grant nothing. With `--check`, the
/// statements of each step are checked against the budgets of a reference
/// file (`bench/reference.json`, run in CI).
pub(crate) struct BenchCommand;

impl BenchCommand {
    pub(crate) const DATABASE: &'static str = "crisol_bench";
    pub(crate) const LINES_PER_ORDER: usize = 10;
    pub(crate) const PAGE_SIZE: i64 = 80;
    pub(crate) const USER_MODEL: &'static str = "res.users";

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
            Self::LINES_PER_ORDER,
            registry.module_order().join(", "),
            options.user.as_deref().unwrap_or("the superuser")
        );
        let mut steps = Vec::new();
        let begin =
            async |user: &Option<UserContext>| -> Result<Environment, Box<dyn std::error::Error>> {
                let environment = Environment::begin(registry.clone(), &pool).await?;
                let Some(user) = user else {
                    return Ok(environment);
                };
                let mut environment = environment;
                let policy = engine.policy(&mut environment, user).await?;
                Ok(environment
                    .with_context(|context| {
                        context
                            .with_user(user.user_id)
                            .with_companies(user.company_ids.clone())
                            .with_company(user.company_id)
                            .with_language(&user.language)
                    })
                    .with_access_policy(policy))
            };

        let mut environment = begin(&user).await?;
        let partners: Vec<FieldValues> = (0..records)
            .map(|index| {
                FieldValues::new()
                    .with("name", format!("Contact {index:07}"))
                    .with("email", format!("contact{index}@example.com"))
                    .with("city", if index % 3 == 0 { "Lima" } else { "Arequipa" })
            })
            .collect();
        let started = Self::mark(&environment);
        let created = environment.create("res.partner", partners).await?;
        steps.push(Self::step(
            &environment,
            started,
            "create contacts (one call)",
            records,
        ));
        environment.commit().await?;

        let mut environment = begin(&user).await?;
        let domain = DomainParser::parse_text(
            r#"[["name", "ilike", "contact 00012"], ["city", "=", "Lima"]]"#,
        )?;
        let started = Self::mark(&environment);
        let page = environment
            .search(
                "res.partner",
                &domain,
                &SearchOptions::new().limit(Self::PAGE_SIZE),
            )
            .await?;
        environment.search_count("res.partner", &domain).await?;
        steps.push(Self::step(
            &environment,
            started,
            "list view: ilike search + count",
            page.len(),
        ));

        let broad = DomainParser::parse_text(r#"[["city", "=", "Lima"]]"#)?;
        let started = Self::mark(&environment);
        let page = environment
            .search(
                "res.partner",
                &broad,
                &SearchOptions::new().limit(Self::PAGE_SIZE),
            )
            .await?;
        environment
            .search_count_with(
                "res.partner",
                &broad,
                &SearchOptions::new().count_limit(10_001),
            )
            .await?;
        steps.push(Self::step(
            &environment,
            started,
            "list view: ordered page + limited count",
            page.len(),
        ));

        let started = Self::mark(&environment);
        let first_page = environment.browse(
            "res.partner",
            created.ids()[..(Self::PAGE_SIZE as usize).min(records)].to_vec(),
        );
        first_page
            .read(&mut environment, &["name", "email", "city", "active"])
            .await?;
        steps.push(Self::step(
            &environment,
            started,
            "read one page (80 records)",
            first_page.len(),
        ));

        let started = Self::mark(&environment);
        let groups = environment
            .read_group("res.partner", &Domain::all(), "city", &[])
            .await?;
        steps.push(Self::step(
            &environment,
            started,
            "group contacts by city",
            groups.len(),
        ));

        let tenth = records / 10;
        let started = Self::mark(&environment);
        environment
            .browse("res.partner", created.ids()[..tenth].to_vec())
            .write(&mut environment, FieldValues::new().with("city", "Cusco"))
            .await?;
        steps.push(Self::step(
            &environment,
            started,
            "write one field on 10% of contacts",
            tenth,
        ));
        environment.commit().await?;

        let mut environment = begin(&user).await?;
        let hundredth = (records / 100).max(1);
        let started = Self::mark(&environment);
        environment
            .browse(
                "res.partner",
                created.ids()[tenth..tenth + hundredth].to_vec(),
            )
            .write(
                &mut environment,
                FieldValues::new().with("email", "changed@example.com"),
            )
            .await?;
        steps.push(Self::step(
            &environment,
            started,
            "write the email (tracked) on 1% of contacts",
            hundredth,
        ));
        environment.commit().await?;

        let order_count = (records / 100).max(1);
        let orders: Vec<FieldValues> = (0..order_count)
            .map(|index| {
                let lines = (0..Self::LINES_PER_ORDER)
                    .map(|line| {
                        FieldValues::new()
                            .with("name", format!("Product {line}"))
                            .with("quantity", Decimal::from(line as i64 + 1))
                            .with("price_unit", Decimal::new(1999, 2))
                    })
                    .collect();
                FieldValues::new()
                    .with("name", format!("SO{index:06}"))
                    .with("partner_id", created.ids()[index % records])
                    .with("line_ids", Value::Children(lines))
            })
            .collect();
        let mut environment = begin(&None).await?;
        let started = Self::mark(&environment);
        let created_orders = environment.create("bench.order", orders).await?;
        steps.push(Self::step(
            &environment,
            started,
            "create orders with lines + totals",
            order_count * Self::LINES_PER_ORDER,
        ));

        let lines = environment
            .search(
                "bench.order.line",
                &DomainParser::parse_text(r#"[["order_id.name", "=like", "SO0000%"]]"#)?,
                &SearchOptions::new(),
            )
            .await?;
        let started = Self::mark(&environment);
        lines
            .write(
                &mut environment,
                FieldValues::new().with("quantity", Decimal::from(5)),
            )
            .await?;
        steps.push(Self::step(
            &environment,
            started,
            "edit lines: recompute subtotals + totals",
            lines.len(),
        ));

        let started = Self::mark(&environment);
        created_orders
            .read(&mut environment, &["name", "amount_total", "line_count"])
            .await?;
        steps.push(Self::step(
            &environment,
            started,
            "read all order totals",
            created_orders.len(),
        ));
        environment.commit().await?;

        let mut environment = begin(&None).await?;
        let started = Self::mark(&environment);
        environment
            .browse("bench.order", created_orders.ids().to_vec())
            .unlink(&mut environment)
            .await?;
        steps.push(Self::step(
            &environment,
            started,
            "delete all orders (lines cascade)",
            order_count,
        ));
        environment.commit().await?;
        if let Some(reference) = &options.reference {
            BenchReference::load(reference)?.check(records, &options.modules, &steps)?;
            println!("\nquery budgets of {}: ok", reference.display());
        }
        Ok(())
    }

    /// The user context of a login, to run steps with their permissions.
    async fn user(
        registry: &Arc<Registry>,
        pool: &PgPool,
        login: &str,
    ) -> Result<UserContext, Box<dyn std::error::Error>> {
        let mut environment = Environment::begin(registry.clone(), pool).await?;
        let found = environment
            .search(
                Self::USER_MODEL,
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

    fn mark(environment: &Environment) -> (Instant, u64) {
        (Instant::now(), environment.query_count())
    }

    /// The step measured since `started`, printed.
    fn step(
        environment: &Environment,
        started: (Instant, u64),
        name: &str,
        rows: usize,
    ) -> BenchStep {
        let step = BenchStep {
            name: name.to_owned(),
            rows,
            elapsed: started.0.elapsed(),
            queries: environment.query_count() - started.1,
        };
        step.print();
        step
    }
}
