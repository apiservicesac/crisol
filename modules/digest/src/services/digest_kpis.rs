use std::sync::Arc;

use chrono::{DateTime, Duration, Utc};
use crisol_core::{CodeTerm, Value};
use crisol_orm::{Environment, OrmError, RegistryBuilder};

use super::{DigestKpi, KpiFigure};
use crate::DigestModule;
use crate::models::Digest;

pub struct DigestKpis;

impl DigestKpis {
    pub const LAST_DAY: CodeTerm = CodeTerm::new(DigestModule::NAME, "Last 24 hours", file!());
    pub const LAST_WEEK: CodeTerm = CodeTerm::new(DigestModule::NAME, "Last 7 Days", file!());
    pub const LAST_MONTH: CodeTerm = CodeTerm::new(DigestModule::NAME, "Last 30 Days", file!());
    pub const PERIODS: [(CodeTerm, i64); 3] = [
        (Self::LAST_DAY, 1),
        (Self::LAST_WEEK, 7),
        (Self::LAST_MONTH, 30),
    ];

    pub fn register(registry: &mut RegistryBuilder, kpi: impl DigestKpi + 'static) {
        let kpi: Arc<dyn DigestKpi> = Arc::new(kpi);
        registry.contribute(kpi);
    }

    pub async fn figures(
        environment: &mut Environment,
        digest: i64,
        company: i64,
        now: DateTime<Utc>,
    ) -> Result<Vec<KpiFigure>, OrmError> {
        let kpis: Vec<Arc<dyn DigestKpi>> = environment
            .registry()
            .contributions::<Arc<dyn DigestKpi>>()
            .to_vec();
        let fields: Vec<&str> = kpis.iter().map(|kpi| kpi.field()).collect();
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Digest::NAME, vec![digest])
                    .read(environment, &fields)
                    .await
            })
            .await?;
        let Some(row) = rows.first() else {
            return Ok(Vec::new());
        };
        let mut figures = Vec::new();
        for kpi in kpis
            .iter()
            .filter(|kpi| row.get(kpi.field()) == Some(&Value::Boolean(true)))
        {
            let mut values = Vec::new();
            for (period, days) in Self::PERIODS {
                let length = Duration::days(days);
                let current = kpi.value(environment, company, now - length, now).await?;
                let previous = kpi
                    .value(environment, company, now - length - length, now - length)
                    .await?;
                let margin = (previous != 0.0).then(|| (current - previous) / previous * 100.0);
                values.push((environment.translate(&period), current, margin));
            }
            figures.push(KpiFigure {
                label: environment.translate(&kpi.label()),
                values,
            });
        }
        Ok(figures)
    }
}
