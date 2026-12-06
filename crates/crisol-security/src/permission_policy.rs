use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use crisol_orm::sql::SqlFragment;
use crisol_orm::{
    AccessFuture, AccessPolicy, AccessRule, Environment, FieldAccess, FieldAttachments, OrmError,
};

use crate::{
    AttachmentRule, DocumentRule, FieldAccessLoader, GrantCompiler, GrantLoader, GrantRow,
    GrantValidator, ModelPermissions, PermissionEngine, PermissionSubject, PredicateAlgebra,
    RelatedTarget, SecurityError,
};

/// The access policy of one user for one request. Rules come from the
/// engine's shared cache; once the request changes permissions it compiles
/// them again from its own transaction and keeps them to itself.
pub struct PermissionPolicy {
    engine: Arc<PermissionEngine>,
    subject: PermissionSubject,
    /// Set once this request changed permissions: its rules are private.
    changed: Mutex<Option<HashMap<String, Arc<ModelPermissions>>>>,
}

/// The future of a rule compilation, boxed for the related scope recursion.
type RuleFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Arc<AccessRule>, SecurityError>> + Send + 'a>>;

impl PermissionPolicy {
    /// Models whose changes alter compiled permissions; base's change
    /// observer grows the permission generation when they change.
    pub const WATCHED_MODELS: [&'static str; 4] = [
        "res.groups",
        "res.users",
        "crisol.grant",
        "crisol.field.access",
    ];
    /// Models whose records are validated after every change.
    pub const VALIDATED_MODELS: [&'static str; 2] = ["crisol.grant", "crisol.field.access"];
    /// How many related scopes a rule may follow.
    pub const MAX_DEPTH: usize = 4;

    pub fn new(engine: Arc<PermissionEngine>, subject: PermissionSubject) -> Self {
        Self {
            engine,
            subject,
            changed: Mutex::new(None),
        }
    }

    pub fn subject(&self) -> &PermissionSubject {
        &self.subject
    }

    /// The grants and field access of a model for this subject.
    pub async fn model_permissions(
        &self,
        environment: &mut Environment,
        model: &str,
    ) -> Result<Arc<ModelPermissions>, SecurityError> {
        let key = self.subject.cache_key(model);
        if let Some(found) = self.cached(&key) {
            return Ok(found);
        }
        environment.registry().model(model)?;
        let grants = GrantLoader::for_subject(environment, model, &self.subject).await?;
        let field_access = FieldAccessLoader::load(environment, model, &self.subject).await?;
        let permissions = Arc::new(ModelPermissions::new(grants, field_access));
        self.store(key, permissions.clone());
        Ok(permissions)
    }

    fn cached(&self, key: &str) -> Option<Arc<ModelPermissions>> {
        match self.changed.lock().ok()?.as_ref() {
            Some(private) => private.get(key).cloned(),
            None => self.engine.cache.get(self.subject.generation, key),
        }
    }

    fn store(&self, key: String, permissions: Arc<ModelPermissions>) {
        let Ok(mut changed) = self.changed.lock() else {
            return;
        };
        match changed.as_mut() {
            Some(private) => {
                private.insert(key, permissions);
            }
            None => self
                .engine
                .cache
                .store(self.subject.generation, key, permissions),
        }
    }

    /// The rule of an operation, compiled once per subject and generation.
    pub fn rule_at<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        operation: &'a str,
        depth: usize,
    ) -> RuleFuture<'a> {
        Box::pin(async move {
            let permissions = self.model_permissions(environment, model).await?;
            if let Some(rule) = permissions.rule(operation) {
                return Ok(rule);
            }
            let mut rule = self
                .compile(environment, model, operation, &permissions.grants, depth)
                .await?;
            if model == FieldAttachments::MODEL && rule.allowed {
                let attachments =
                    AttachmentRule::predicate(self, environment, operation, depth).await?;
                rule.predicate = Some(match rule.predicate.take() {
                    Some(predicate) => PredicateAlgebra::all(&[predicate, attachments]),
                    None => attachments,
                });
            }
            let rule = Arc::new(rule);
            permissions.store_rule(operation, rule.clone());
            Ok(rule)
        })
    }

    /// Grants are ORed, restrictions ANDed, prohibitions ANDed negated.
    pub async fn compile(
        &self,
        environment: &mut Environment,
        model: &str,
        operation: &str,
        grants: &[GrantRow],
        depth: usize,
    ) -> Result<AccessRule, SecurityError> {
        let relevant: Vec<&GrantRow> = grants
            .iter()
            .filter(|grant| grant.covers(operation))
            .collect();
        let allows: Vec<&GrantRow> = relevant
            .iter()
            .copied()
            .filter(|grant| grant.effect == GrantRow::ALLOW)
            .collect();
        if allows.is_empty() || relevant.iter().any(|grant| grant.denies_everything()) {
            return Ok(AccessRule::denied(model, operation));
        }
        let mut granted = Vec::new();
        for grant in &allows {
            if let Some(predicate) = self
                .grant_predicate(environment, model, operation, grant, depth)
                .await?
            {
                granted.push(predicate);
            }
        }
        let mut restrictions = Vec::new();
        let mut prohibitions = Vec::new();
        for grant in relevant
            .iter()
            .filter(|grant| grant.effect != GrantRow::ALLOW)
        {
            let Some(predicate) = self
                .grant_predicate(environment, model, operation, grant, depth)
                .await?
            else {
                continue;
            };
            if grant.effect == GrantRow::DENY {
                prohibitions.push(predicate);
            } else {
                restrictions.push(predicate);
            }
        }
        let predicate = PredicateAlgebra::all(&[
            PredicateAlgebra::any(&granted),
            PredicateAlgebra::all(&restrictions),
            PredicateAlgebra::not(&PredicateAlgebra::any(&prohibitions)),
        ]);
        Ok(AccessRule {
            model: model.to_owned(),
            operation: operation.to_owned(),
            allowed: !predicate.is_false(),
            predicate: Some(predicate),
        })
    }

    /// The records one grant covers for an operation; `None` when a grant
    /// for every model (`*`) does not fit this one.
    async fn grant_predicate(
        &self,
        environment: &mut Environment,
        model: &str,
        operation: &str,
        grant: &GrantRow,
        depth: usize,
    ) -> Result<Option<SqlFragment>, SecurityError> {
        let compiled = self
            .compile_grant(environment, model, operation, grant, depth)
            .await;
        match compiled {
            Err(_) if grant.model != model => Ok(None),
            other => other.map(Some),
        }
    }

    async fn compile_grant(
        &self,
        environment: &mut Environment,
        model: &str,
        operation: &str,
        grant: &GrantRow,
        depth: usize,
    ) -> Result<SqlFragment, SecurityError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let scope = if grant.scope != GrantCompiler::RELATED_SCOPE {
            GrantCompiler::scope(schema, grant, &self.subject)?
        } else if depth >= Self::MAX_DEPTH {
            SqlFragment::constant(false)
        } else {
            match GrantCompiler::related_target(schema, grant)? {
                RelatedTarget::Record { comodel, field } => {
                    let parent = self
                        .rule_at(
                            environment,
                            &comodel,
                            GrantCompiler::parent_operation(operation),
                            depth + 1,
                        )
                        .await?;
                    GrantCompiler::related(schema, registry.model(&comodel)?, &field, &parent)?
                }
                RelatedTarget::Document { field, model_field } => {
                    DocumentRule::predicate(
                        self,
                        environment,
                        model,
                        &field,
                        &model_field,
                        operation,
                        depth,
                    )
                    .await?
                }
            }
        };
        let domain =
            GrantCompiler::domain(environment, schema, grant.domain.as_deref(), &self.subject)
                .await?;
        Ok(PredicateAlgebra::all(&[scope, domain]))
    }

    /// The predicate of one grant alone, for explanations.
    pub async fn grant_records(
        &self,
        environment: &mut Environment,
        model: &str,
        operation: &str,
        grant: &GrantRow,
    ) -> Result<SqlFragment, SecurityError> {
        self.compile_grant(environment, model, operation, grant, 0)
            .await
    }

    async fn changed_records(
        &self,
        environment: &mut Environment,
        model: &str,
    ) -> Result<(), SecurityError> {
        if !Self::WATCHED_MODELS.contains(&model) {
            return Ok(());
        }
        if let Ok(mut changed) = self.changed.lock() {
            *changed = Some(HashMap::new());
        }
        if Self::VALIDATED_MODELS.contains(&model) {
            GrantValidator::validate(environment, &self.subject).await?;
        }
        Ok(())
    }
}

impl AccessPolicy for PermissionPolicy {
    fn user_id(&self) -> i64 {
        self.subject.user_id
    }

    fn rule<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        operation: &'a str,
    ) -> AccessFuture<'a, Arc<AccessRule>> {
        Box::pin(async move {
            self.rule_at(environment, model, operation, 0)
                .await
                .map_err(OrmError::from)
        })
    }

    fn field_access<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> AccessFuture<'a, Arc<FieldAccess>> {
        Box::pin(async move {
            let permissions = self
                .model_permissions(environment, model)
                .await
                .map_err(OrmError::from)?;
            Ok(permissions.field_access.clone())
        })
    }

    fn records_changed<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> AccessFuture<'a, ()> {
        Box::pin(async move {
            self.changed_records(environment, model)
                .await
                .map_err(OrmError::from)
        })
    }
}
