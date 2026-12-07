use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_orm::{Environment, SearchOptions};
use serde_json::json;

use crate::{
    ExternalIdentifier, ExternalIdentifierStore, LoaderError, OdooDomain, OdooDomainTranslator,
    OdooPermission, OdooPermissionSource, PermissionImportReport,
};

/// Turns Odoo access rows, record rules and `ir.access` records into
/// Crisol permissions (`crisol.grant`), keeping their external identifiers
/// so importing again updates them:
///
/// - an access row becomes a grant of its group (everyone without group);
/// - a global rule becomes a restriction; a group rule becomes a grant of
///   the group limited to its domain, and the operations it covers are
///   taken out of that group's imported access grants on the model, as Odoo
///   20 merged them;
/// - an `ir.access` with group is a grant, without group a restriction;
///   `(field, 'access', op)` becomes the related scope.
///
/// Domains that cannot be translated leave the permission inactive.
pub struct OdooPermissionImporter;

impl OdooPermissionImporter {
    pub const GRANT_MODEL: &'static str = "crisol.grant";
    pub const IMPORTED_ACCESS: &'static str = "Imported from Odoo ir.model.access";
    pub const IMPORTED_RULE: &'static str = "Imported from Odoo ir.rule";
    pub const IMPORTED_ACCESS_20: &'static str = "Imported from Odoo ir.access";
    const MODEL_PREFIX: &'static str = "model_";

    pub async fn import(
        environment: &mut Environment,
        module: &str,
        permissions: &[OdooPermission],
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
        permission: &OdooPermission,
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
            let identifier = ExternalIdentifier::parse(reference, module)?;
            match ExternalIdentifierStore::lookup(environment, &identifier).await? {
                Some((_, group_id, _)) => groups.push((reference.replace('.', "_"), group_id)),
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
            .with("active", permission.active)
            .with("scope", "all")
            .with("domain", Value::Null)
            .with("related_field", Value::Null);
        let mut note = match permission.source {
            OdooPermissionSource::ModelAccess => Self::IMPORTED_ACCESS.to_owned(),
            OdooPermissionSource::RecordRule => Self::IMPORTED_RULE.to_owned(),
            OdooPermissionSource::Access => Self::IMPORTED_ACCESS_20.to_owned(),
        };
        match OdooDomainTranslator::translate(permission.domain.as_deref().unwrap_or_default()) {
            Ok(OdooDomain::Records(Some(domain))) => values.insert("domain", Value::Text(domain)),
            Ok(OdooDomain::Records(None)) => {}
            Ok(OdooDomain::Related(field)) => {
                values.insert("scope", Value::from("related"));
                values.insert("related_field", Value::Text(field));
            }
            Err(reason) => {
                values.insert("active", Value::Boolean(false));
                note = format!("{note}; inactive: {reason}");
                report
                    .warnings
                    .push(format!("{label}: left inactive, {reason}"));
            }
        }
        values.insert("note", Value::Text(note));
        let restriction =
            groups.is_empty() && permission.source != OdooPermissionSource::ModelAccess;
        values.insert(
            "effect",
            Value::from(if restriction { "restrict" } else { "allow" }),
        );
        if groups.is_empty() {
            values.insert("operations", Value::Text(permission.operations.join(",")));
            let identifier = ExternalIdentifier::parse(&permission.xml_id, module)?;
            return Self::save(environment, &identifier, values, report).await;
        }
        for (position, (group_name, group_id)) in groups.iter().enumerate() {
            let mut operations = permission.operations.clone();
            if permission.source == OdooPermissionSource::RecordRule {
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
            let identifier = ExternalIdentifier::parse(&name, module)?;
            let values = values
                .clone()
                .with("group_id", *group_id)
                .with("operations", operations.join(","));
            Self::save(environment, &identifier, values, report).await?;
        }
        Ok(())
    }

    /// Takes the rule's operations out of the group's imported access
    /// grants on the model; returns the operations the rule grant gives.
    async fn narrow_access(
        environment: &mut Environment,
        model: &str,
        group_id: i64,
        rule_operations: &[String],
        label: &str,
        report: &mut PermissionImportReport,
    ) -> Result<Vec<String>, LoaderError> {
        let domain = Domain::condition("model", DomainOperator::Equal, json!(model))
            .and(Domain::condition(
                "group_id",
                DomainOperator::Equal,
                json!(group_id),
            ))
            .and(Domain::condition(
                "note",
                DomainOperator::Equal,
                json!(Self::IMPORTED_ACCESS),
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
            let operations: Vec<String> = grant
                .get("operations")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .split(',')
                .map(str::to_owned)
                .collect();
            given.extend(
                operations
                    .iter()
                    .filter(|operation| rule_operations.contains(operation))
                    .cloned(),
            );
            let remaining: Vec<String> = operations
                .into_iter()
                .filter(|operation| !rule_operations.contains(operation))
                .collect();
            let id = grant
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let values = if remaining.is_empty() {
                FieldValues::new().with("active", false)
            } else {
                FieldValues::new().with("operations", remaining.join(","))
            };
            environment
                .browse(Self::GRANT_MODEL, vec![id])
                .write(environment, values)
                .await?;
        }
        given.sort();
        given.dedup();
        Ok(given)
    }

    async fn save(
        environment: &mut Environment,
        identifier: &ExternalIdentifier,
        values: FieldValues,
        report: &mut PermissionImportReport,
    ) -> Result<(), LoaderError> {
        report.identifiers.push(identifier.clone());
        match ExternalIdentifierStore::lookup(environment, identifier).await? {
            Some((_, record_id, _)) => {
                environment
                    .browse(Self::GRANT_MODEL, vec![record_id])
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

    /// The model of `model_res_partner` (or `base.model_res_partner`).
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
