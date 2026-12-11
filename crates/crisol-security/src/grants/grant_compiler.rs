use crisol_core::{DomainParser, FieldKind, Value};
use crisol_orm::sql::{DomainCompiler, SqlFragment, SqlIdentifier, SqlParameters};
use crisol_orm::{AccessRule, Environment, ModelSchema};

use crate::{DomainPlaceholders, GrantRow, PermissionSubject, RelatedTarget, SecurityError};

/// Turns the pieces of a grant into record predicates: its scope and its
/// domain.
pub(crate) struct GrantCompiler;

impl GrantCompiler {
    pub(crate) const COMPANY_SCOPE: &'static str = "company";
    pub(crate) const OWN_SCOPE: &'static str = "own";
    pub(crate) const RELATED_SCOPE: &'static str = "related";
    pub(crate) const RELATED_ALIAS: &'static str = "related_record";

    /// The records of every scope but `related`; a scope that is no longer
    /// known covers no record.
    pub(crate) fn scope(
        schema: &ModelSchema,
        grant: &GrantRow,
        subject: &PermissionSubject,
    ) -> Result<SqlFragment, SecurityError> {
        let alias = SqlFragment::ALIAS;
        let mut parameters = SqlParameters::new();
        let sql = match grant.scope.as_str() {
            Self::COMPANY_SCOPE => {
                if !schema.has_field(ModelSchema::COMPANY_ID) {
                    return Ok(SqlFragment::constant(true));
                }
                let column = SqlIdentifier::qualified(alias, ModelSchema::COMPANY_ID)?;
                let company = parameters
                    .push_value(&FieldKind::Integer, &Value::Integer(subject.company_id))?;
                format!("({column} IS NULL OR {column} = {company})")
            }
            Self::OWN_SCOPE => {
                let column = SqlIdentifier::qualified(alias, schema.owner_field())?;
                let user =
                    parameters.push_value(&FieldKind::Integer, &Value::Integer(subject.user_id))?;
                format!("{column} = {user}")
            }
            GrantRow::ALL_SCOPE => return Ok(SqlFragment::constant(true)),
            _ => return Ok(SqlFragment::constant(false)),
        };
        Ok(SqlFragment::new(sql, parameters))
    }

    /// The records whose many2one `field` points to a record the parent
    /// rule lets through.
    pub(crate) fn related(
        schema: &ModelSchema,
        parent_schema: &ModelSchema,
        field: &str,
        parent_rule: &AccessRule,
    ) -> Result<SqlFragment, SecurityError> {
        if !parent_rule.allowed {
            return Ok(SqlFragment::constant(false));
        }
        let mut parameters = SqlParameters::new();
        let column = SqlIdentifier::qualified(SqlFragment::ALIAS, &schema.field(field)?.name)?;
        let sql = match parent_rule.record_predicate() {
            None => format!("{column} IS NOT NULL"),
            Some(predicate) => {
                let condition = parameters.append(predicate, Self::RELATED_ALIAS);
                format!(
                    "{column} IN (SELECT {}.\"id\" FROM {} {} WHERE COALESCE(({condition}), FALSE))",
                    Self::RELATED_ALIAS,
                    SqlIdentifier::quote(&parent_schema.table)?,
                    Self::RELATED_ALIAS
                )
            }
        };
        Ok(SqlFragment::new(sql, parameters))
    }

    /// The JSON domain of a grant, with its placeholders replaced.
    pub(crate) async fn domain(
        environment: &mut Environment,
        schema: &ModelSchema,
        text: Option<&str>,
        subject: &PermissionSubject,
    ) -> Result<SqlFragment, SecurityError> {
        let text = text.map(str::trim).unwrap_or_default();
        if text.is_empty() || text == "[]" {
            return Ok(SqlFragment::constant(true));
        }
        let json: serde_json::Value = serde_json::from_str(text).map_err(|error| {
            SecurityError::InvalidPermission(format!("invalid domain `{text}`: {error}"))
        })?;
        let json = DomainPlaceholders::substitute(&json, subject)?;
        let domain = DomainParser::parse(&json)?;
        let domain = environment.resolve_hierarchy(&schema.name, &domain).await?;
        let registry = environment.registry().clone();
        let mut parameters = SqlParameters::new();
        let sql = DomainCompiler::new(&registry, &mut parameters, &subject.language).compile(
            schema,
            SqlFragment::ALIAS,
            &domain,
        )?;
        Ok(SqlFragment::new(sql, parameters))
    }

    /// What a related scope follows: a stored many2one, or a record
    /// reference (an integer with a `model_field`).
    pub(crate) fn related_target(
        schema: &ModelSchema,
        grant: &GrantRow,
    ) -> Result<RelatedTarget, SecurityError> {
        let field_name = grant.related_field.as_deref().unwrap_or_default();
        let field = schema.field(field_name)?;
        match (&field.kind, &field.model_field) {
            (FieldKind::Many2one { comodel, .. }, _) if field.has_column() => {
                Ok(RelatedTarget::Record {
                    comodel: comodel.clone(),
                    field: field_name.to_owned(),
                })
            }
            (FieldKind::Integer, Some(model_field)) => Ok(RelatedTarget::Document {
                field: field_name.to_owned(),
                model_field: model_field.clone(),
            }),
            _ => Err(SecurityError::InvalidPermission(format!(
                "permission `{}`: `{field_name}` is not a stored many2one nor a record reference of `{}`",
                grant.name, schema.name
            ))),
        }
    }

    /// The operation required on the parent record of a related scope:
    /// reading needs read, anything else needs write.
    pub(crate) fn parent_operation(operation: &str) -> &'static str {
        match operation {
            "read" | "export" | "print" => "read",
            _ => "write",
        }
    }
}
