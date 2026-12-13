use std::sync::Arc;
use std::time::Instant;

use crisol_core::{Domain, DomainParser, FieldValues, GroupBy, Value};
use crisol_module_base::models::Partner;
use crisol_orm::{Environment, Registry, SearchOptions};
use crisol_security::{PermissionEngine, UserContext};
use rust_decimal::Decimal;
use sqlx::postgres::PgPool;

use super::BenchStep;

pub(crate) struct BenchRun<'a> {
    pub registry: Arc<Registry>,
    pub pool: &'a PgPool,
    pub engine: Arc<PermissionEngine>,
    pub user: Option<UserContext>,
    pub records: usize,
    pub steps: Vec<BenchStep>,
}

impl BenchRun<'_> {
    pub(crate) const LINES_PER_ORDER: usize = 10;
    pub(crate) const PAGE_SIZE: i64 = 80;

    async fn begin(&self, as_user: bool) -> Result<Environment, Box<dyn std::error::Error>> {
        let mut environment = Environment::begin(self.registry.clone(), self.pool).await?;
        let Some(user) = self.user.as_ref().filter(|_| as_user) else {
            return Ok(environment);
        };
        let policy = self.engine.policy(&mut environment, user).await?;
        Ok(user.enter(environment, policy))
    }

    pub(crate) async fn create_contacts(&mut self) -> Result<Vec<i64>, Box<dyn std::error::Error>> {
        let records = self.records;
        let mut environment = self.begin(true).await?;
        let partners: Vec<FieldValues> = (0..records)
            .map(|index| {
                FieldValues::new()
                    .with("name", format!("Contact {index:07}"))
                    .with("email", format!("contact{index}@example.com"))
                    .with("city", if index % 3 == 0 { "Lima" } else { "Arequipa" })
            })
            .collect();
        let started = Self::mark(&environment);
        let created = environment.create(Partner::NAME, partners).await?;
        self.record(&environment, started, "create contacts (one call)", records);
        environment.commit().await?;
        Ok(created.ids().to_vec())
    }

    pub(crate) async fn browse_contacts(
        &mut self,
        created: &[i64],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let records = self.records;
        let mut environment = self.begin(true).await?;
        let domain = DomainParser::parse_text(
            r#"[["name", "ilike", "contact 00012"], ["city", "=", "Lima"]]"#,
        )?;
        let started = Self::mark(&environment);
        let page = environment
            .search(
                Partner::NAME,
                &domain,
                &SearchOptions::new().limit(Self::PAGE_SIZE),
            )
            .await?;
        environment
            .search_count(Partner::NAME, &domain, &SearchOptions::new())
            .await?;
        self.record(
            &environment,
            started,
            "list view: ilike search + count",
            page.len(),
        );

        let broad = DomainParser::parse_text(r#"[["city", "=", "Lima"]]"#)?;
        let started = Self::mark(&environment);
        let page = environment
            .search(
                Partner::NAME,
                &broad,
                &SearchOptions::new().limit(Self::PAGE_SIZE),
            )
            .await?;
        environment
            .search_count(
                Partner::NAME,
                &broad,
                &SearchOptions::new().count_limit(10_001),
            )
            .await?;
        self.record(
            &environment,
            started,
            "list view: ordered page + limited count",
            page.len(),
        );

        let started = Self::mark(&environment);
        let first_page = environment.browse(
            Partner::NAME,
            created[..(Self::PAGE_SIZE as usize).min(records)].to_vec(),
        );
        first_page
            .read(&mut environment, &["name", "email", "city", "active"])
            .await?;
        self.record(
            &environment,
            started,
            "read one page (80 records)",
            first_page.len(),
        );

        let started = Self::mark(&environment);
        let groups = environment
            .read_group(Partner::NAME, &Domain::all(), &GroupBy::field("city"), &[])
            .await?;
        self.record(
            &environment,
            started,
            "group contacts by city",
            groups.len(),
        );
        environment.commit().await?;
        Ok(())
    }

    pub(crate) async fn write_contacts(
        &mut self,
        created: &[i64],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let records = self.records;
        let mut environment = self.begin(true).await?;
        let tenth = records / 10;
        let started = Self::mark(&environment);
        environment
            .browse(Partner::NAME, created[..tenth].to_vec())
            .write(&mut environment, FieldValues::new().with("city", "Cusco"))
            .await?;
        self.record(
            &environment,
            started,
            "write one field on 10% of contacts",
            tenth,
        );
        environment.commit().await?;

        let mut environment = self.begin(true).await?;
        let hundredth = (records / 100).max(1);
        let started = Self::mark(&environment);
        environment
            .browse(Partner::NAME, created[tenth..tenth + hundredth].to_vec())
            .write(
                &mut environment,
                FieldValues::new().with("email", "changed@example.com"),
            )
            .await?;
        self.record(
            &environment,
            started,
            "write the email (tracked) on 1% of contacts",
            hundredth,
        );
        environment.commit().await?;
        Ok(())
    }

    pub(crate) async fn orders(
        &mut self,
        partners: &[i64],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let records = self.records;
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
                    .with("partner_id", partners[index % records])
                    .with("line_ids", Value::Children(lines))
            })
            .collect();
        let mut environment = self.begin(false).await?;
        let started = Self::mark(&environment);
        let created_orders = environment.create("bench.order", orders).await?;
        self.record(
            &environment,
            started,
            "create orders with lines + totals",
            order_count * Self::LINES_PER_ORDER,
        );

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
        self.record(
            &environment,
            started,
            "edit lines: recompute subtotals + totals",
            lines.len(),
        );

        let started = Self::mark(&environment);
        created_orders
            .read(&mut environment, &["name", "amount_total", "line_count"])
            .await?;
        self.record(
            &environment,
            started,
            "read all order totals",
            created_orders.len(),
        );
        environment.commit().await?;

        let mut environment = self.begin(false).await?;
        let started = Self::mark(&environment);
        environment
            .browse("bench.order", created_orders.ids().to_vec())
            .unlink(&mut environment)
            .await?;
        self.record(
            &environment,
            started,
            "delete all orders (lines cascade)",
            order_count,
        );
        environment.commit().await?;
        Ok(())
    }

    fn mark(environment: &Environment) -> (Instant, u64) {
        (Instant::now(), environment.query_count())
    }

    fn record(
        &mut self,
        environment: &Environment,
        started: (Instant, u64),
        name: &str,
        rows: usize,
    ) {
        let step = BenchStep {
            name: name.to_owned(),
            rows,
            elapsed: started.0.elapsed(),
            queries: environment.query_count() - started.1,
        };
        step.print();
        self.steps.push(step);
    }
}
