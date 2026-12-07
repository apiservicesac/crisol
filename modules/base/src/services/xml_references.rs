use crisol_core::{CrisolError, Domain, DomainOperator, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use crate::models::ExternalIdentifier;

/// Resolves `module.name` external identifiers to record ids, as Odoo's
/// `env.ref`, read as the superuser.
pub struct XmlReferences;

impl XmlReferences {
    pub async fn record_id(environment: &mut Environment, xml_id: &str) -> Result<i64, OrmError> {
        let unknown =
            || CrisolError::Validation(format!("External ID not found in the system: {xml_id}"));
        let (module, name) = xml_id.split_once('.').ok_or_else(unknown)?;
        let domain = Domain::condition("module", DomainOperator::Equal, json!(module)).and(
            Domain::condition("name", DomainOperator::Equal, json!(name)),
        );
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        ExternalIdentifier::NAME,
                        &domain,
                        &["res_id"],
                        &SearchOptions::new().limit(1),
                    )
                    .await
            })
            .await;
        rows?
            .first()
            .and_then(|row| row.get("res_id").and_then(Value::as_integer))
            .ok_or_else(|| unknown().into())
    }
}
