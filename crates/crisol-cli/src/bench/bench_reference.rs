use std::path::Path;

use serde_json::Value as Json;

use super::BenchStep;

/// The query budgets of a benchmark run, from a JSON file kept in the
/// repository (`bench/reference.json`): the records and modules it was
/// measured with and the most statements each step may run. Statement
/// counts do not depend on the machine, so CI fails on a regression of
/// set-based SQL (a loop per record) whatever the runner's speed; times
/// are printed, not checked.
pub(crate) struct BenchReference {
    pub records: usize,
    pub modules: Vec<String>,
    pub queries: Vec<(String, u64)>,
}

impl BenchReference {
    pub(crate) fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let json: Json = serde_json::from_str(&std::fs::read_to_string(path)?)?;
        let records = json
            .get("records")
            .and_then(Json::as_u64)
            .ok_or("the reference needs `records`")?;
        let modules = json
            .get("modules")
            .and_then(Json::as_array)
            .map(|modules| {
                modules
                    .iter()
                    .filter_map(Json::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let queries = json
            .get("queries")
            .and_then(Json::as_object)
            .ok_or("the reference needs `queries`")?
            .iter()
            .map(|(step, budget)| Ok((step.clone(), budget.as_u64().ok_or("budgets are numbers")?)))
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
        Ok(Self {
            records: usize::try_from(records)?,
            modules,
            queries,
        })
    }

    /// Fails when the run is not comparable or a step ran more statements
    /// than its budget; a step the reference lacks fails too, so new steps
    /// get a budget.
    pub(crate) fn check(
        &self,
        records: usize,
        modules: &[String],
        steps: &[BenchStep],
    ) -> Result<(), Box<dyn std::error::Error>> {
        if records != self.records || modules != self.modules.as_slice() {
            return Err(format!(
                "the reference was measured with {} records and modules {:?}",
                self.records, self.modules
            )
            .into());
        }
        let mut failures = Vec::new();
        for step in steps {
            match self.queries.iter().find(|(name, _)| name == &step.name) {
                Some((_, budget)) if step.queries > *budget => failures.push(format!(
                    "{}: {} queries, budget {budget}",
                    step.name, step.queries
                )),
                Some(_) => {}
                None => failures.push(format!("{}: no budget in the reference", step.name)),
            }
        }
        if failures.is_empty() {
            return Ok(());
        }
        Err(format!("query budgets exceeded:\n{}", failures.join("\n")).into())
    }
}
