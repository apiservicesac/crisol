use crisol_core::{Domain, ExternalIdentifier, FieldValues, Value};
use crisol_orm::{Environment, ExternalIdentifierStore, ModelSchema, Operation, SearchOptions};
use crisol_security::GrantEffect;
use serde_json::json;

use crate::{
    AccessFileKind, ImportedDomain, ImportedDomainTranslator, ImportedPermission, LoaderError,
    PermissionImportReport,
};

pub struct AccessFileImporter;

impl AccessFileImporter {
    pub const GRANT_MODEL: &'static str = "crisol.grant";
    pub const IMPORTED_FROM: &'static str = "imported_from";
    const MODEL_PREFIX: &'static str = "model_";

    pub async fn import(
        environment: &mut Environment,
        module: &str,
        permissions: &[ImportedPermission],
        report: &mut PermissionImportReport,
    ) -> Result<(), LoaderError> {
        for permission in permissions {
            Self::import_one(environment, module, permission, report).await?;
        }
        Ok(())
    }

    async fn import_one(
        environment: &mut Environment,
        module: &str,
        permission: &ImportedPermission,
        report: &mut PermissionImportReport,
    ) -> Result<(), LoaderError> {
        let label = format!("{} `{}`", permission.source.model(), permission.xml_id);
        let Some(model) = Self::model(environment, &permission.model_reference) else {
            report.skipped += 1;
            report.warnings.push(format!(
                "{label}: unknown model `{}`",
                permission.model_reference
            ));
            return Ok(());
        };
        if permission.operations.is_empty() {
            report.skipped += 1;
            report.warnings.push(format!("{label}: no operation"));
            return Ok(());
        }
        let mut groups = Vec::new();
        for reference in &permission.group_references {
            let identifier = ExternalIdentifier::parse_in(reference, module)?;
            match ExternalIdentifierStore::lookup(environment, &identifier).await? {
                Some(group) => groups.push((reference.replace('.', "_"), group.res_id)),
                None => report
                    .warnings
                    .push(format!("{label}: unknown group `{reference}`")),
            }
        }
        if !permission.group_references.is_empty() && groups.is_empty() {
            report.skipped += 1;
            return Ok(());
        }
        let mut values = FieldValues::new()
            .with("name", permission.name.as_str())
            .with("model", model.as_str())
            .with(ModelSchema::ACTIVE, permission.active)
            .with("scope", "all")
            .with("domain", Value::Null)
            .with("related_field", Value::Null)
            .with("note", Value::Null)
            .with(Self::IMPORTED_FROM, permission.source.imported_from());
        match ImportedDomainTranslator::translate(permission.domain.as_deref().unwrap_or_default())
        {
            Ok(ImportedDomain::Records(Some(domain))) => {
                values.insert("domain", Value::Text(domain))
            }
            Ok(ImportedDomain::Records(None)) => {}
            Ok(ImportedDomain::Related(field)) => {
                values.insert("scope", Value::from("related"));
                values.insert("related_field", Value::Text(field));
            }
            Err(reason) => {
                values.insert(ModelSchema::ACTIVE, Value::Boolean(false));
                values.insert("note", Value::Text(format!("Inactive: {reason}")));
                report
                    .warnings
                    .push(format!("{label}: left inactive, {reason}"));
            }
        }
        let restriction = groups.is_empty() && permission.source != AccessFileKind::ModelAccess;
        let effect = if restriction {
            GrantEffect::Restrict
        } else {
            GrantEffect::Allow
        };
        values.insert("effect", effect.into());
        if groups.is_empty() {
            values.insert("operations", Self::operations_text(&permission.operations));
            let identifier = ExternalIdentifier::parse_in(&permission.xml_id, module)?;
            return Self::save(environment, &identifier, values, report).await;
        }
        for (position, (group_name, group_id)) in groups.iter().enumerate() {
            let mut operations = permission.operations.clone();
            if permission.source == AccessFileKind::RecordRule {
                operations = Self::narrow_access(
                    environment,
                    &model,
                    *group_id,
                    &operations,
                    &label,
                    report,
                )
                .await?;
            }
            let name = if position == 0 {
                permission.xml_id.clone()
            } else {
                format!("{}_{group_name}", permission.xml_id)
            };
            let identifier = ExternalIdentifier::parse_in(&name, module)?;
            let values = values
                .clone()
                .with("group_id", *group_id)
                .with("operations", Self::operations_text(&operations));
            Self::save(environment, &identifier, values, report).await?;
        }
        Ok(())
    }

    async fn narrow_access(
        environment: &mut Environment,
        model: &str,
        group_id: i64,
        rule_operations: &[Operation],
        label: &str,
        report: &mut PermissionImportReport,
    ) -> Result<Vec<Operation>, LoaderError> {
        let domain = Domain::equal("model", json!(model))
            .and(Domain::equal("group_id", json!(group_id)))
            .and(Domain::equal(
                Self::IMPORTED_FROM,
                json!(AccessFileKind::ModelAccess.imported_from()),
            ));
        let grants = environment
            .search_read(
                Self::GRANT_MODEL,
                &domain,
                &["operations"],
                &SearchOptions::new().include_archived(),
            )
            .await?;
        if grants.is_empty() {
            report.warnings.push(format!(
                "{label}: the group has no access row on `{model}`; the rule gives its operations, review it"
            ));
            return Ok(rule_operations.to_vec());
        }
        let mut given = Vec::new();
        for grant in &grants {
            let (taken, remaining): (Vec<Operation>, Vec<Operation>) = grant
                .get("operations")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .split(',')
                .filter_map(Operation::parse)
                .partition(|operation| rule_operations.contains(operation));
            given.extend(taken);
            let id = grant
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let values = if remaining.is_empty() {
                FieldValues::new().with(ModelSchema::ACTIVE, false)
            } else {
                FieldValues::new().with("operations", Self::operations_text(&remaining))
            };
            environment
                .browse(Self::GRANT_MODEL, vec![id])
                .write(environment, values)
                .await?;
        }
        given.sort_by(|left, right| left.code().cmp(right.code()));
        given.dedup();
        Ok(given)
    }

    fn operations_text(operations: &[Operation]) -> Value {
        let codes: Vec<&str> = operations.iter().map(Operation::code).collect();
        Value::Text(codes.join(","))
    }

    async fn save(
        environment: &mut Environment,
        identifier: &ExternalIdentifier,
        values: FieldValues,
        report: &mut PermissionImportReport,
    ) -> Result<(), LoaderError> {
        report.identifiers.push(identifier.clone());
        match ExternalIdentifierStore::lookup(environment, identifier).await? {
            Some(grant) => {
                environment
                    .browse(Self::GRANT_MODEL, vec![grant.res_id])
                    .write(environment, values)
                    .await?;
                report.updated += 1;
            }
            None => {
                let created = environment.create(Self::GRANT_MODEL, vec![values]).await?;
                ExternalIdentifierStore::register(
                    environment,
                    identifier,
                    Self::GRANT_MODEL,
                    created.ids()[0],
                    false,
                )
                .await?;
                report.created += 1;
            }
        }
        Ok(())
    }

    fn model(environment: &Environment, reference: &str) -> Option<String> {
        let name = reference.rsplit('.').next().unwrap_or(reference);
        let table = name.strip_prefix(Self::MODEL_PREFIX)?;
        environment
            .registry()
            .models()
            .find(|schema| schema.name.replace('.', "_") == table)
            .map(|schema| schema.name.clone())
    }
}
