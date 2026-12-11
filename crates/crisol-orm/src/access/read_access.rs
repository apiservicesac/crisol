use std::collections::HashMap;

use crate::records::CompanyRule;
use crate::sql::{SqlFragment, SqlParameters};
use crate::{ModelSchema, OrmError};

/// What one search may see when access is enforced: the read rule of the
/// searched model, and the read rules of the models its domain enters
/// through relations (`partner_id.city`, `line_ids any [...]`) with the
/// user's companies, so a subquery never matches records the user could
/// not read. Without enforcement it restricts nothing.
#[derive(Debug, Clone, Default)]
pub(crate) struct ReadAccess {
    record_predicate: Option<SqlFragment>,
    enforced: bool,
    company_ids: Vec<i64>,
    relation_predicates: HashMap<String, Option<SqlFragment>>,
}

impl ReadAccess {
    pub(crate) fn new(record_predicate: Option<SqlFragment>) -> Self {
        Self {
            record_predicate,
            ..Self::default()
        }
    }

    /// Relations are searched as the user of these companies.
    pub(crate) fn enforce(&mut self, company_ids: &[i64]) {
        self.enforced = true;
        self.company_ids = company_ids.to_vec();
    }

    /// The read rule of a model searched through a relation; `None` when
    /// the user reads all of its records.
    pub(crate) fn relate(&mut self, comodel: &str, predicate: Option<SqlFragment>) {
        self.relation_predicates
            .insert(comodel.to_owned(), predicate);
    }

    /// The records of the searched model the user may read; `None` for all.
    pub(crate) fn record_predicate(&self) -> Option<&SqlFragment> {
        self.record_predicate.as_ref()
    }

    /// The condition a subquery on `schema` (aliased `alias`) adds: the
    /// company rule and the model's read rule. `None` when nothing applies.
    pub(crate) fn relation_condition(
        &self,
        schema: &ModelSchema,
        alias: &str,
        parameters: &mut SqlParameters,
    ) -> Result<Option<String>, OrmError> {
        if !self.enforced {
            return Ok(None);
        }
        let mut conditions = Vec::new();
        if let Some(company) = CompanyRule::condition(schema, alias, &self.company_ids, parameters)?
        {
            conditions.push(company);
        }
        if let Some(Some(predicate)) = self.relation_predicates.get(&schema.name) {
            conditions.push(format!(
                "COALESCE(({}), FALSE)",
                parameters.append(predicate, alias)
            ));
        }
        Ok((!conditions.is_empty()).then(|| conditions.join(" AND ")))
    }
}
