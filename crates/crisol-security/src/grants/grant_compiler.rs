use crisol_core::{DomainParser, FieldKind, Value};
use crisol_orm::sql::{DomainCompiler, SqlFragment, SqlIdentifier, SqlParameters};
use crisol_orm::{AccessRule, Environment, ModelSchema};

use crate::{DomainPlaceholders, GrantRow, PermissionSubject, RelatedTarget, SecurityError};
use crisol_orm::sql::TableAlias;

pub(crate) struct GrantCompiler;

impl GrantCompiler {
    pub(crate) fn company(
        schema: &ModelSchema,
        subject: &PermissionSubject,
    ) -> Result<SqlFragment, SecurityError> {
        let Some(company_field) = schema.company_field() else {
            return Ok(SqlFragment::constant(true));
        };
        let mut parameters = SqlParameters::new();
        let column = SqlIdentifier::qualified(TableAlias::RULE_TARGET, company_field)?;
        let company = parameters.push_value(
            &FieldKind::Integer,
            &Value::Integer(subject.user.company_id),
        )?;
        Ok(SqlFragment::new(
            format!("({column} IS NULL OR {column} = {company})"),
            parameters,
        ))
    }

    pub(crate) fn own(
        schema: &ModelSchema,
        subject: &PermissionSubject,
    ) -> Result<SqlFragment, SecurityError> {
        let mut parameters = SqlParameters::new();
        let column = SqlIdentifier::qualified(TableAlias::RULE_TARGET, schema.owner_field())?;
        let user =
            parameters.push_value(&FieldKind::Integer, &Value::Integer(subject.user.user_id))?;
        Ok(SqlFragment::new(format!("{column} = {user}"), parameters))
    }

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
        let column = SqlIdentifier::qualified(TableAlias::RULE_TARGET, &schema.field(field)?.name)?;
        let sql = match parent_rule.record_predicate() {
            None => format!("{column} IS NOT NULL"),
            Some(predicate) => {
                let condition = parameters.append(predicate, TableAlias::RELATED);
                let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
                format!(
                    "{column} IN (SELECT {}.{id_column} FROM {} {} WHERE COALESCE(({condition}), FALSE))",
                    TableAlias::RELATED,
                    SqlIdentifier::quote(parent_schema.table())?,
                    TableAlias::RELATED
                )
            }
        };
        Ok(SqlFragment::new(sql, parameters))
    }

    pub(crate) async fn domain(
        environment: &mut Environment,
        schema: &ModelSchema,
        grant: &GrantRow,
        subject: &PermissionSubject,
    ) -> Result<SqlFragment, SecurityError> {
        let Some(stored) = grant.restricting_domain() else {
            return Ok(SqlFragment::constant(true));
        };
        let json = DomainPlaceholders::substitute(stored.json(), subject)?;
        let domain = DomainParser::parse(&json)?;
        let domain = environment
            .resolve_hierarchy(schema.name(), &domain)
            .await?;
        let registry = environment.registry().clone();
        let mut parameters = SqlParameters::new();
        let sql = DomainCompiler::new(&registry, &mut parameters, &subject.user.language).compile(
            schema,
            TableAlias::RULE_TARGET,
            &domain,
        )?;
        Ok(SqlFragment::new(sql, parameters))
    }

    pub(crate) fn related_target(
        schema: &ModelSchema,
        grant: &GrantRow,
        field_name: &str,
    ) -> Result<RelatedTarget, SecurityError> {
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
                grant.name,
                schema.name()
            ))),
        }
    }
}
