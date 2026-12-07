use crisol_core::{FieldValues, Value};
use crisol_loader::{LanguageInstaller, TranslationOverwrite};
use crisol_orm::Environment;

use crate::{ApiError, ServerState};

/// Turning languages on through the API (`res.lang`, `active = true`)
/// loads the terms of every installed module for them, like Odoo.
pub(crate) struct LanguageActivation;

impl LanguageActivation {
    /// Codes of the languages among `ids` that a write of `values` turns on.
    pub(crate) async fn activated_by(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        values: &FieldValues,
    ) -> Result<Vec<String>, ApiError> {
        if model != LanguageInstaller::LANGUAGE_MODEL
            || values.get("active") != Some(&Value::Boolean(true))
        {
            return Ok(Vec::new());
        }
        let rows = environment
            .browse(model, ids.to_vec())
            .read(environment, &["code", "active"])
            .await?;
        Ok(rows
            .iter()
            .filter(|row| row.get("active") != Some(&Value::Boolean(true)))
            .filter_map(|row| row.get("code").and_then(Value::as_text))
            .map(str::to_owned)
            .collect())
    }

    pub(crate) async fn load_terms(
        environment: &mut Environment,
        state: &ServerState,
        codes: &[String],
    ) -> Result<(), ApiError> {
        if codes.is_empty() {
            return Ok(());
        }
        let modules = environment.registry().module_order().to_vec();
        LanguageInstaller::load_terms(
            environment,
            &state.translations,
            &modules,
            codes,
            TranslationOverwrite::UpdatableRecords,
        )
        .await?;
        Ok(())
    }
}
