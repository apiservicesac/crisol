use crisol_core::{CrisolError, Domain, DomainOperator, Value};
use serde_json::json;

use super::SearchOptions;
use crate::{Environment, OrmError};

/// Resolves external identifiers (`module.name`) to the record they name,
/// reading `ir.model.data` as the superuser: Odoo's `env.ref`. Every
/// module and kernel crate goes through `Environment::reference`.
pub(crate) struct ExternalReference;

impl ExternalReference {
    /// The model that keeps the external identifiers.
    pub(crate) const MODEL: &'static str = "ir.model.data";

    /// The record id of `module.name`, if the identifier exists (and names
    /// a record of `model`, when given).
    pub(crate) async fn resolve(
        environment: &mut Environment,
        xml_id: &str,
        model: Option<&str>,
    ) -> Result<Option<i64>, OrmError> {
        let Some((module, name)) = xml_id.split_once('.') else {
            return Err(Self::unknown(xml_id).into());
        };
        let mut domain = Domain::condition("module", DomainOperator::Equal, json!(module)).and(
            Domain::condition("name", DomainOperator::Equal, json!(name)),
        );
        if let Some(model) = model {
            domain = domain.and(Domain::condition(
                "model",
                DomainOperator::Equal,
                json!(model),
            ));
        }
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::MODEL,
                        &domain,
                        &["res_id"],
                        &SearchOptions::new().limit(1),
                    )
                    .await
            })
            .await?;
        Ok(rows
            .first()
            .and_then(|row| row.get("res_id").and_then(Value::as_integer)))
    }

    pub(crate) fn unknown(xml_id: &str) -> CrisolError {
        CrisolError::Validation(format!("External ID not found in the system: {xml_id}"))
    }
}
