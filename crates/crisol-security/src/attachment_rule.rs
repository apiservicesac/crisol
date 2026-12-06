use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{SqlFragment, SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, FieldAttachments, ModelSchema};
use sqlx::Row;

use crate::{
    DocumentRule, GrantCompiler, PermissionPolicy, PermissionSubject, PredicateAlgebra,
    SecurityError,
};

/// Which attachments a user may use, as Odoo's `ir.attachment._check_access`,
/// added by the permission engine to every rule of `ir.attachment` (so the
/// ORM enforces it on searches, reads, writes, creates and deletes):
///
/// - a public attachment can be read by anyone;
/// - an attachment of a record (`res_model`, `res_id`) follows the record:
///   reading it needs the record's `read` rule, anything else its `write`
///   rule (Odoo's `create`/`unlink` as `write`);
/// - an attachment of no record belongs to its creator and administrators.
///
/// Contents, sizes, types and field links are read-only for everyone
/// (`crisol.field.access` records of base): the server sets them.
pub struct AttachmentRule;

impl AttachmentRule {
    pub const SYSTEM_GROUP_MODULE: &'static str = "base";
    pub const SYSTEM_GROUP_NAME: &'static str = "group_system";
    pub const RES_MODEL: &'static str = "res_model";
    pub const RES_ID: &'static str = "res_id";

    /// The attachments the subject may do `operation` on.
    pub async fn predicate(
        policy: &PermissionPolicy,
        environment: &mut Environment,
        operation: &str,
        depth: usize,
    ) -> Result<SqlFragment, SecurityError> {
        let mut parts = vec![Self::own(environment, policy.subject()).await?];
        if GrantCompiler::parent_operation(operation) == "read" {
            parts.push(Self::column_is(
                "public",
                &FieldKind::Boolean,
                &Value::Boolean(true),
            )?);
        }
        if depth < PermissionPolicy::MAX_DEPTH {
            parts.push(
                DocumentRule::predicate(
                    policy,
                    environment,
                    FieldAttachments::MODEL,
                    Self::RES_ID,
                    Self::RES_MODEL,
                    operation,
                    depth,
                )
                .await?,
            );
        }
        Ok(PredicateAlgebra::any(&parts))
    }

    /// Attachments of no record: the creator's, or every one for administrators.
    async fn own(
        environment: &mut Environment,
        subject: &PermissionSubject,
    ) -> Result<SqlFragment, SecurityError> {
        let res_id = SqlIdentifier::qualified(SqlFragment::ALIAS, Self::RES_ID)?;
        let unattached = SqlFragment::new(
            format!("({res_id} IS NULL OR {res_id} = 0)"),
            SqlParameters::new(),
        );
        if Self::is_system(environment, subject).await? {
            return Ok(unattached);
        }
        let creator = Self::column_is(
            ModelSchema::CREATE_UID,
            &FieldKind::Integer,
            &Value::Integer(subject.user_id),
        )?;
        Ok(PredicateAlgebra::all(&[unattached, creator]))
    }

    fn column_is(
        column: &str,
        kind: &FieldKind,
        value: &Value,
    ) -> Result<SqlFragment, SecurityError> {
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_value(kind, value)?;
        Ok(SqlFragment::new(
            format!(
                "{} = {placeholder}",
                SqlIdentifier::qualified(SqlFragment::ALIAS, column)?
            ),
            parameters,
        ))
    }

    async fn is_system(
        environment: &mut Environment,
        subject: &PermissionSubject,
    ) -> Result<bool, SecurityError> {
        let mut parameters = SqlParameters::new();
        let module = parameters.push_text(Self::SYSTEM_GROUP_MODULE);
        let name = parameters.push_text(Self::SYSTEM_GROUP_NAME);
        let groups = parameters.push_ids(&subject.group_ids);
        let sql = format!(
            "SELECT EXISTS (SELECT 1 FROM \"ir_model_data\" WHERE \"module\" = {module} \
             AND \"name\" = {name} AND \"res_id\" = ANY({groups}))"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        Ok(rows
            .first()
            .map(|row| row.try_get::<bool, _>(0))
            .transpose()?
            .unwrap_or(false))
    }
}
