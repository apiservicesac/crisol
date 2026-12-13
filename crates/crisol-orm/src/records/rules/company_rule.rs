use crate::sql::{SqlIdentifier, SqlParameters};
use crate::{ModelSchema, OrmError};

pub(crate) struct CompanyRule;

impl CompanyRule {
    pub(crate) fn condition(
        schema: &ModelSchema,
        alias: &str,
        company_ids: &[i64],
        parameters: &mut SqlParameters,
    ) -> Result<Option<String>, OrmError> {
        let Some(company_field) = schema.company_field() else {
            return Ok(None);
        };
        if company_ids.is_empty() {
            return Ok(None);
        }
        let column = SqlIdentifier::qualified(alias, company_field)?;
        let placeholder = parameters.push_ids(company_ids);
        Ok(Some(format!(
            "({column} IS NULL OR {column} = ANY({placeholder}))"
        )))
    }
}
