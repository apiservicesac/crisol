use std::collections::HashMap;

use crate::records::CompanyRule;
use crate::sql::{SqlFragment, SqlParameters};
use crate::{ModelSchema, OrmError};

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

    pub(crate) fn enforce(&mut self, company_ids: &[i64]) {
        self.enforced = true;
        self.company_ids = company_ids.to_vec();
    }

    pub(crate) fn relate(&mut self, comodel: &str, predicate: Option<SqlFragment>) {
        self.relation_predicates
            .insert(comodel.to_owned(), predicate);
    }

    pub(crate) fn record_predicate(&self) -> Option<&SqlFragment> {
        self.record_predicate.as_ref()
    }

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
