use crate::models::BaseGroups;
use crisol_core::{BoxFuture, FieldKind, Value};
use crisol_orm::sql::TableAlias;
use crisol_orm::sql::{SqlFragment, SqlIdentifier, SqlParameters};
use crisol_orm::{Attachment, Environment, ModelSchema, Operation};
use crisol_security::{
    DocumentRule, PermissionPolicy, PermissionSubject, PredicateAlgebra, RuleExtension,
    SecurityError,
};

pub struct AttachmentRule;

impl AttachmentRule {
    const RES_MODEL: &'static str = "res_model";
    const RES_ID: &'static str = "res_id";
    const PUBLIC: &'static str = "public";

    async fn predicate(
        policy: &PermissionPolicy,
        environment: &mut Environment,
        operation: &Operation,
        depth: usize,
    ) -> Result<SqlFragment, SecurityError> {
        let mut parts = vec![Self::own(environment, policy.subject()).await?];
        if DocumentRule::record_operation(operation) == Operation::Read {
            parts.push(Self::column_is(
                Self::PUBLIC,
                &FieldKind::Boolean,
                &Value::Boolean(true),
            )?);
        }
        if depth < PermissionPolicy::MAX_DEPTH {
            parts.push(
                DocumentRule::predicate(
                    policy,
                    environment,
                    Attachment::NAME,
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

    async fn own(
        environment: &mut Environment,
        subject: &PermissionSubject,
    ) -> Result<SqlFragment, SecurityError> {
        let res_id = SqlIdentifier::qualified(TableAlias::RULE_TARGET, Self::RES_ID)?;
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
            &Value::Integer(subject.user.user_id),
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
                SqlIdentifier::qualified(TableAlias::RULE_TARGET, column)?
            ),
            parameters,
        ))
    }

    async fn is_system(
        environment: &mut Environment,
        subject: &PermissionSubject,
    ) -> Result<bool, SecurityError> {
        let system = environment.reference_optional(&BaseGroups::SYSTEM).await?;
        Ok(system.is_some_and(|group_id| subject.user.group_ids.contains(&group_id)))
    }
}

impl RuleExtension for AttachmentRule {
    fn model(&self) -> &str {
        Attachment::NAME
    }

    fn predicate<'a>(
        &'a self,
        policy: &'a PermissionPolicy,
        environment: &'a mut Environment,
        operation: &'a Operation,
        depth: usize,
    ) -> BoxFuture<'a, Result<SqlFragment, SecurityError>> {
        Box::pin(Self::predicate(policy, environment, operation, depth))
    }
}
