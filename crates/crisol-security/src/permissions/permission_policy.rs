use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use crisol_core::BoxFuture;
use crisol_orm::sql::SqlFragment;
use crisol_orm::{AccessPolicy, AccessRule, Environment, FieldAccess, Operation, OrmError};

use crate::{
    DocumentRule, FieldAccessLoader, FieldPermission, Grant, GrantCompiler, GrantEffect,
    GrantLoader, GrantRow, GrantScope, GrantValidator, ModelPermissions, PermissionCacheKey,
    PermissionEngine, PermissionGeneration, PermissionSubject, PredicateAlgebra, RelatedTarget,
    RuleExtensions, SecurityError,
};

pub struct PermissionPolicy {
    engine: Arc<PermissionEngine>,
    subject: PermissionSubject,
    changed: Mutex<Option<HashMap<PermissionCacheKey, Arc<ModelPermissions>>>>,
}

impl PermissionPolicy {
    pub(crate) const VALIDATED_MODELS: [&'static str; 2] = [Grant::NAME, FieldPermission::NAME];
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

    fn cached(&self, key: &PermissionCacheKey) -> Option<Arc<ModelPermissions>> {
        match self
            .changed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            Some(private) => private.get(key).cloned(),
            None => self.engine.cache.get(self.subject.generation, key),
        }
    }

    fn store(&self, key: PermissionCacheKey, permissions: Arc<ModelPermissions>) {
        let mut changed = self.changed.lock().unwrap_or_else(PoisonError::into_inner);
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

    pub fn rule_at<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        operation: &'a Operation,
        depth: usize,
    ) -> BoxFuture<'a, Result<Arc<AccessRule>, SecurityError>> {
        Box::pin(async move {
            let permissions = self.model_permissions(environment, model).await?;
            if let Some(rule) = permissions.rule(operation) {
                return Ok(rule);
            }
            let mut rule = self
                .compile(environment, model, operation, &permissions.grants, depth)
                .await?;
            if rule.allowed {
                let extensions =
                    RuleExtensions::predicates(self, environment, model, operation, depth).await?;
                if !extensions.is_empty() {
                    let mut parts: Vec<SqlFragment> = rule.predicate.take().into_iter().collect();
                    parts.extend(extensions);
                    rule.predicate = Some(PredicateAlgebra::all(&parts));
                }
            }
            let rule = Arc::new(rule);
            // Deeper rules may have cut a related scope at MAX_DEPTH, so only complete ones are kept.
            if depth == 0 {
                permissions.store_rule(operation, rule.clone());
            }
            Ok(rule)
        })
    }

    pub async fn compile(
        &self,
        environment: &mut Environment,
        model: &str,
        operation: &Operation,
        grants: &[GrantRow],
        depth: usize,
    ) -> Result<AccessRule, SecurityError> {
        let relevant: Vec<&GrantRow> = grants
            .iter()
            .filter(|grant| grant.covers(operation))
            .collect();
        let given = relevant
            .iter()
            .any(|grant| grant.effect == GrantEffect::Allow);
        if !given || relevant.iter().any(|grant| grant.denies_everything()) {
            return Ok(AccessRule::denied(model, operation));
        }
        let mut granted = Vec::new();
        let mut restrictions = Vec::new();
        let mut prohibitions = Vec::new();
        for grant in relevant {
            let predicate = self
                .compile_grant(environment, model, operation, grant, depth)
                .await?;
            match grant.effect {
                GrantEffect::Allow => granted.push(predicate),
                GrantEffect::Restrict => restrictions.push(predicate),
                GrantEffect::Deny => prohibitions.push(predicate),
            }
        }
        let predicate = PredicateAlgebra::all(&[
            PredicateAlgebra::any(&granted),
            PredicateAlgebra::all(&restrictions),
            PredicateAlgebra::not(&PredicateAlgebra::any(&prohibitions)),
        ]);
        Ok(AccessRule {
            model: model.to_owned(),
            operation: operation.clone(),
            allowed: !predicate.is_false(),
            predicate: Some(predicate),
        })
    }

    async fn compile_grant(
        &self,
        environment: &mut Environment,
        model: &str,
        operation: &Operation,
        grant: &GrantRow,
        depth: usize,
    ) -> Result<SqlFragment, SecurityError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let scope = match &grant.scope {
            GrantScope::All => SqlFragment::constant(true),
            GrantScope::Company => GrantCompiler::company(schema, &self.subject)?,
            GrantScope::Own => GrantCompiler::own(schema, &self.subject)?,
            GrantScope::Related { .. } if depth >= Self::MAX_DEPTH => SqlFragment::constant(false),
            GrantScope::Related { field } => {
                match GrantCompiler::related_target(schema, grant, field)? {
                    RelatedTarget::Record { comodel, field } => {
                        let parent = self
                            .rule_at(
                                environment,
                                &comodel,
                                &DocumentRule::record_operation(operation),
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
            }
        };
        let domain = GrantCompiler::domain(environment, schema, grant, &self.subject).await?;
        Ok(PredicateAlgebra::all(&[scope, domain]))
    }

    pub async fn grant_records(
        &self,
        environment: &mut Environment,
        model: &str,
        operation: &Operation,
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
        if !PermissionGeneration::watches(environment, model) {
            return Ok(());
        }
        *self.changed.lock().unwrap_or_else(PoisonError::into_inner) = Some(HashMap::new());
        if Self::VALIDATED_MODELS.contains(&model) {
            GrantValidator::validate(environment, &self.subject).await?;
        }
        Ok(())
    }
}

impl AccessPolicy for PermissionPolicy {
    fn user_id(&self) -> i64 {
        self.subject.user.user_id
    }

    fn rule<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        operation: &'a Operation,
    ) -> BoxFuture<'a, Result<Arc<AccessRule>, OrmError>> {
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
    ) -> BoxFuture<'a, Result<Arc<FieldAccess>, OrmError>> {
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
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            self.changed_records(environment, model)
                .await
                .map_err(OrmError::from)
        })
    }
}
