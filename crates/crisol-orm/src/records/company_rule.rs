use crisol_core::FieldKind;

use crate::sql::{SqlIdentifier, SqlParameters};
use crate::{ModelSchema, OrmError};

/// The automatic multi-company record rule: records of the allowed companies,
/// or shared records without company. Always an indexable condition.
pub(crate) struct CompanyRule;

impl CompanyRule {
    pub(crate) fn condition(
        schema: &ModelSchema,
        alias: &str,
        company_ids: &[i64],
        parameters: &mut SqlParameters,
    ) -> Result<Option<String>, OrmError> {
        let applies = !company_ids.is_empty()
            && schema.field(ModelSchema::COMPANY_ID).is_ok_and(|field| {
                matches!(field.kind, FieldKind::Many2one { .. }) && field.has_column()
            });
        if !applies {
            return Ok(None);
        }
        let column = SqlIdentifier::qualified(alias, ModelSchema::COMPANY_ID)?;
        let placeholder = parameters.push_ids(company_ids);
        Ok(Some(format!(
            "({column} IS NULL OR {column} = ANY({placeholder}))"
        )))
    }
}
