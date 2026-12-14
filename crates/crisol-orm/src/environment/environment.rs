use std::collections::HashMap;
use std::sync::Arc;

use crisol_core::{
    CodeTerm, CrisolError, Domain, ExternalIdentifier, FieldValues, GroupBy, UserMessage,
};
use sqlx::postgres::{PgPool, PgRow};
use sqlx::{AssertSqlSafe, Postgres, Transaction};

use super::{EnvironmentContext, EnvironmentServices, SearchOptions};
use crate::access::{
    AccessPolicy, AccessRule, FieldAccess, FieldAccessResolver, Operation, RecordGuard,
};
use crate::records::{
    CreateExecutor, DigitsResolver, DisplayNameResolver, GroupExecutor, HierarchyResolver,
    OnchangeExecutor, SearchExecutor,
};
use crate::sql::SqlStatement;
use crate::{ExternalIdentifierStore, GroupCombination, GroupRow, OrmError, RecordSet, Registry};

pub struct Environment {
    registry: Arc<Registry>,
    transaction: Transaction<'static, Postgres>,
    context: EnvironmentContext,
    services: EnvironmentServices,
    access_policy: Option<Arc<dyn AccessPolicy>>,
    sudo_depth: u32,
    query_count: u64,
    modules_marked: bool,
}

impl Environment {
    pub(crate) const CHECK_VIOLATION: &'static str = "23514";

    pub async fn begin(registry: Arc<Registry>, pool: &PgPool) -> Result<Self, OrmError> {
        Ok(Self {
            registry,
            transaction: pool.begin().await?,
            context: EnvironmentContext::default(),
            services: EnvironmentServices::default(),
            access_policy: None,
            sudo_depth: 0,
            query_count: 0,
            modules_marked: false,
        })
    }

    pub async fn begin_with(
        registry: Arc<Registry>,
        pool: &PgPool,
        services: &EnvironmentServices,
    ) -> Result<Self, OrmError> {
        let mut environment = Self::begin(registry, pool).await?;
        environment.services = services.clone();
        Ok(environment)
    }

    pub fn with_context(
        mut self,
        change: impl FnOnce(EnvironmentContext) -> EnvironmentContext,
    ) -> Self {
        self.context = change(self.context);
        self
    }

    pub fn with_services(
        mut self,
        change: impl FnOnce(EnvironmentServices) -> EnvironmentServices,
    ) -> Self {
        self.services = change(self.services);
        self
    }

    pub fn context(&self) -> &EnvironmentContext {
        &self.context
    }

    pub fn context_mut(&mut self) -> &mut EnvironmentContext {
        &mut self.context
    }

    pub fn mark_modules(&mut self) {
        self.modules_marked = true;
    }

    pub fn modules_marked(&self) -> bool {
        self.modules_marked
    }

    pub fn services(&self) -> &EnvironmentServices {
        &self.services
    }

    pub fn user_error(&self, message: impl Into<UserMessage>) -> OrmError {
        let message = message.into();
        CrisolError::UserError(message.render(&self.translate(&message.term))).into()
    }

    pub fn translate(&self, term: &CodeTerm) -> String {
        match &self.services.translator {
            Some(translator) => translator.translate(term, self.context.language()),
            None => term.source.to_owned(),
        }
    }

    pub fn with_access_policy(mut self, policy: Arc<dyn AccessPolicy>) -> Self {
        self.access_policy = Some(policy);
        self
    }

    pub fn set_access_policy(
        &mut self,
        policy: Option<Arc<dyn AccessPolicy>>,
    ) -> Option<Arc<dyn AccessPolicy>> {
        std::mem::replace(&mut self.access_policy, policy)
    }

    pub fn access_policy(&self) -> Option<&Arc<dyn AccessPolicy>> {
        self.access_policy.as_ref()
    }

    pub fn enforces_access(&self) -> bool {
        self.access_policy.is_some() && self.sudo_depth == 0
    }

    pub async fn as_superuser<T>(&mut self, operation: impl AsyncFnOnce(&mut Self) -> T) -> T {
        self.sudo_depth += 1;
        let result = operation(self).await;
        self.sudo_depth = self.sudo_depth.saturating_sub(1);
        result
    }

    pub async fn in_language<T>(
        &mut self,
        language: &str,
        operation: impl AsyncFnOnce(&mut Self) -> T,
    ) -> T {
        let previous = self.context().language().to_owned();
        self.context_mut().set_language(language);
        let result = operation(self).await;
        self.context_mut().set_language(&previous);
        result
    }

    pub async fn access_rule(
        &mut self,
        model: &str,
        operation: &Operation,
    ) -> Result<Option<Arc<AccessRule>>, OrmError> {
        let Some(policy) = self.access_policy.clone().filter(|_| self.sudo_depth == 0) else {
            return Ok(None);
        };
        policy.rule(self, model, operation).await.map(Some)
    }
    pub async fn field_access(
        &mut self,
        model: &str,
    ) -> Result<Option<Arc<FieldAccess>>, OrmError> {
        FieldAccessResolver::resolve(self, model).await
    }

    pub async fn check_operation(
        &mut self,
        model: &str,
        operation: &Operation,
    ) -> Result<(), OrmError> {
        RecordGuard::rules(self, model, std::slice::from_ref(operation)).await?;
        Ok(())
    }

    pub async fn ensure_operation(
        &mut self,
        model: &str,
        operation: &Operation,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        let rules = RecordGuard::rules(self, model, std::slice::from_ref(operation)).await?;
        RecordGuard::ensure(self, model, ids, &rules).await
    }

    pub async fn resolve_hierarchy(
        &mut self,
        model: &str,
        domain: &Domain,
    ) -> Result<Domain, OrmError> {
        HierarchyResolver::resolve(self, model, domain).await
    }

    pub(crate) async fn records_changed(&mut self, model: &str) -> Result<(), OrmError> {
        let registry = self.registry.clone();
        for observer in registry.change_observers(model) {
            observer.changed(self, model).await?;
        }
        match self.access_policy.clone() {
            Some(policy) => policy.records_changed(self, model).await,
            None => Ok(()),
        }
    }

    pub fn set_registry(&mut self, registry: Arc<Registry>) {
        self.registry = registry;
    }

    pub fn registry(&self) -> &Arc<Registry> {
        &self.registry
    }

    pub fn query_count(&self) -> u64 {
        self.query_count
    }

    pub async fn commit(self) -> Result<(), OrmError> {
        Ok(self.transaction.commit().await?)
    }

    pub async fn rollback(self) -> Result<(), OrmError> {
        Ok(self.transaction.rollback().await?)
    }

    pub async fn reference(&mut self, identifier: &ExternalIdentifier) -> Result<i64, OrmError> {
        self.reference_optional(identifier).await?.ok_or_else(|| {
            CrisolError::Missing(format!("External ID not found in the system: {identifier}"))
                .into()
        })
    }

    pub async fn reference_optional(
        &mut self,
        identifier: &ExternalIdentifier,
    ) -> Result<Option<i64>, OrmError> {
        ExternalIdentifierStore::resolve(self, identifier, None).await
    }

    pub async fn reference_in(
        &mut self,
        model: &str,
        identifier: &ExternalIdentifier,
    ) -> Result<Option<i64>, OrmError> {
        ExternalIdentifierStore::resolve(self, identifier, Some(model)).await
    }

    pub async fn field_digits(
        &mut self,
        model: &str,
    ) -> Result<HashMap<String, (u32, u32)>, OrmError> {
        let registry = self.registry.clone();
        DigitsResolver::resolve(self, registry.model(model)?).await
    }

    pub fn browse(&self, model: &str, ids: Vec<i64>) -> RecordSet {
        RecordSet::new(model, ids)
    }

    pub async fn search(
        &mut self,
        model: &str,
        domain: &Domain,
        options: &SearchOptions,
    ) -> Result<RecordSet, OrmError> {
        let ids = SearchExecutor::search(self, model, domain, options).await?;
        Ok(RecordSet::new(model, ids))
    }

    pub async fn search_read(
        &mut self,
        model: &str,
        domain: &Domain,
        field_names: &[&str],
        options: &SearchOptions,
    ) -> Result<Vec<FieldValues>, OrmError> {
        let records = self.search(model, domain, options).await?;
        records.read(self, field_names).await
    }

    pub async fn search_count(
        &mut self,
        model: &str,
        domain: &Domain,
        options: &SearchOptions,
    ) -> Result<i64, OrmError> {
        SearchExecutor::count(self, model, domain, options).await
    }

    pub async fn read_group(
        &mut self,
        model: &str,
        domain: &Domain,
        group_by: &GroupBy,
        aggregates: &[&str],
    ) -> Result<Vec<GroupRow>, OrmError> {
        GroupExecutor::read_group(self, model, domain, group_by, aggregates).await
    }

    pub async fn read_group_combinations(
        &mut self,
        model: &str,
        domain: &Domain,
        group_bys: &[GroupBy],
        aggregates: &[&str],
    ) -> Result<Vec<GroupCombination>, OrmError> {
        GroupExecutor::read_combinations(self, model, domain, group_bys, aggregates).await
    }

    pub async fn display_names(
        &mut self,
        model: &str,
        ids: &[i64],
    ) -> Result<HashMap<i64, String>, OrmError> {
        self.as_superuser(async |environment| {
            DisplayNameResolver::resolve(environment, model, ids).await
        })
        .await
    }

    pub async fn name_search(
        &mut self,
        model: &str,
        query: &str,
        limit: i64,
    ) -> Result<Vec<(i64, String)>, OrmError> {
        DisplayNameResolver::name_search(self, model, query, limit).await
    }

    pub async fn create(
        &mut self,
        model: &str,
        rows: Vec<FieldValues>,
    ) -> Result<RecordSet, OrmError> {
        let ids = CreateExecutor::create(self, model, rows).await?;
        Ok(RecordSet::new(model, ids))
    }

    pub async fn onchange(
        &mut self,
        model: &str,
        values: FieldValues,
        changed_field: Option<&str>,
    ) -> Result<FieldValues, OrmError> {
        self.check_operation(model, &Operation::Read).await?;
        OnchangeExecutor::onchange(self, model, values, changed_field).await
    }

    pub async fn fetch_all(&mut self, statement: SqlStatement) -> Result<Vec<PgRow>, OrmError> {
        self.query_count += 1;
        tracing::debug!(sql = %statement.sql, "fetch");
        let arguments = statement.parameters.into_arguments()?;
        sqlx::query_with(AssertSqlSafe(statement.sql), arguments)
            .fetch_all(&mut *self.transaction)
            .await
            .map_err(|error| self.database_error(error))
    }

    pub async fn execute(&mut self, statement: SqlStatement) -> Result<u64, OrmError> {
        self.query_count += 1;
        tracing::debug!(sql = %statement.sql, "execute");
        let arguments = statement.parameters.into_arguments()?;
        sqlx::query_with(AssertSqlSafe(statement.sql), arguments)
            .execute(&mut *self.transaction)
            .await
            .map(|result| result.rows_affected())
            .map_err(|error| self.database_error(error))
    }

    fn database_error(&self, error: sqlx::Error) -> OrmError {
        let message = match &error {
            sqlx::Error::Database(database_error)
                if database_error.code().as_deref() == Some(Self::CHECK_VIOLATION) =>
            {
                database_error
                    .constraint()
                    .and_then(|constraint| self.registry.check_message(constraint))
                    .map(|term| self.translate(term))
            }
            _ => None,
        };
        match message {
            Some(message) => CrisolError::UserError(message).into(),
            None => OrmError::Database(error),
        }
    }
}
