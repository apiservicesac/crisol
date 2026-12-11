use std::collections::HashMap;
use std::sync::Arc;

use crisol_core::{CodeTerm, CrisolError, Domain, FieldValues, UserMessage};
use sqlx::postgres::{PgPool, PgRow};
use sqlx::{AssertSqlSafe, Postgres, Transaction};

use super::{EnvironmentContext, EnvironmentServices, ExternalReference, SearchOptions};
use crate::access::{
    AccessPolicy, AccessRule, FieldAccess, FieldAccessResolver, Operation, RecordGuard,
};
use crate::records::{
    CreateExecutor, DigitsResolver, DisplayNameResolver, GroupExecutor, HierarchyResolver,
    OnchangeExecutor, SearchExecutor,
};
use crate::sql::SqlStatement;
use crate::{GroupRow, OrmError, RecordSet, Registry};

/// Everything one request works with: the registry, one short database
/// transaction, its context (`EnvironmentContext`: user, companies,
/// language), the process's services and the access policy. Records are
/// read and written through it, as through Odoo's `env`.
pub struct Environment {
    registry: Arc<Registry>,
    transaction: Transaction<'static, Postgres>,
    context: EnvironmentContext,
    services: EnvironmentServices,
    access_policy: Option<Arc<dyn AccessPolicy>>,
    sudo_depth: u32,
    query_count: u64,
}

impl Environment {
    /// PostgreSQL's SQLSTATE for a violated `CHECK` constraint.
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
        })
    }

    /// Begins a transaction with the process's services (attachment store,
    /// PDF engine, translator).
    pub async fn begin_with(
        registry: Arc<Registry>,
        pool: &PgPool,
        services: &EnvironmentServices,
    ) -> Result<Self, OrmError> {
        let mut environment = Self::begin(registry, pool).await?;
        environment.services = services.clone();
        Ok(environment)
    }

    /// Changes the context: `.with_context(|context| context.with_user(2))`.
    pub fn with_context(
        mut self,
        change: impl FnOnce(EnvironmentContext) -> EnvironmentContext,
    ) -> Self {
        self.context = change(self.context);
        self
    }

    /// Changes the services: `.with_services(|services| services.with_pdf_engine(engine))`.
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

    pub fn services(&self) -> &EnvironmentServices {
        &self.services
    }

    /// The error refusing an operation with a message for the user, in
    /// their language (Odoo's `raise UserError(_(...))`).
    pub fn user_error(&self, message: impl Into<UserMessage>) -> OrmError {
        let message = message.into();
        CrisolError::UserError(message.render(&self.translate(&message.term))).into()
    }

    /// A message of a module in the environment's language (its English
    /// source without a translator), Odoo's `_()`.
    pub fn translate(&self, term: &CodeTerm) -> String {
        match &self.services.translator {
            Some(translator) => translator.translate(term, self.context.language()),
            None => term.source.to_owned(),
        }
    }

    /// Who decides what the user may do. Without a policy the environment
    /// acts as the superuser (installation, command line, tests).
    pub fn with_access_policy(mut self, policy: Arc<dyn AccessPolicy>) -> Self {
        self.access_policy = Some(policy);
        self
    }

    /// Replaces the policy (to act as another user) and returns the previous one.
    pub fn set_access_policy(
        &mut self,
        policy: Option<Arc<dyn AccessPolicy>>,
    ) -> Option<Arc<dyn AccessPolicy>> {
        std::mem::replace(&mut self.access_policy, policy)
    }

    pub fn access_policy(&self) -> Option<&Arc<dyn AccessPolicy>> {
        self.access_policy.as_ref()
    }

    /// Whether operations are checked now: a policy is set and no
    /// `as_superuser` runs.
    pub fn enforces_access(&self) -> bool {
        self.access_policy.is_some() && self.sudo_depth == 0
    }

    /// Runs `operation` as the superuser (Odoo's `sudo()`): access is not
    /// enforced inside it, whatever it answers or fails with. Calls nest;
    /// it is the only place that raises and lowers the superuser depth.
    pub async fn as_superuser<T>(&mut self, operation: impl AsyncFnOnce(&mut Self) -> T) -> T {
        self.sudo_depth += 1;
        let result = operation(self).await;
        self.sudo_depth = self.sudo_depth.saturating_sub(1);
        result
    }

    /// The rule of an operation, `None` when access is not enforced.
    pub async fn access_rule(
        &mut self,
        model: &str,
        operation: &str,
    ) -> Result<Option<Arc<AccessRule>>, OrmError> {
        if !self.enforces_access() {
            return Ok(None);
        }
        let Some(policy) = self.access_policy.clone() else {
            return Ok(None);
        };
        policy.rule(self, model, operation).await.map(Some)
    }
    /// Hidden and read-only fields, `None` when access is not enforced,
    /// see `FieldAccessResolver`.
    pub async fn field_access(
        &mut self,
        model: &str,
    ) -> Result<Option<Arc<FieldAccess>>, OrmError> {
        FieldAccessResolver::resolve(self, model).await
    }

    /// Fails when the user may not do `operation` on `model` at all.
    pub async fn check_operation(&mut self, model: &str, operation: &str) -> Result<(), OrmError> {
        RecordGuard::rules(self, model, &[operation]).await?;
        Ok(())
    }

    /// Fails unless the user may do `operation` (`export`, `print`, a named
    /// operation) on every one of the records; one query at most.
    pub async fn ensure_operation(
        &mut self,
        model: &str,
        operation: &str,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        let rules = RecordGuard::rules(self, model, &[operation]).await?;
        RecordGuard::ensure(self, model, ids, &rules).await
    }

    /// Rewrites `child_of` and `parent_of` conditions into plain ones, as
    /// searches do before compiling a domain (one query per such condition).
    pub async fn resolve_hierarchy(
        &mut self,
        model: &str,
        domain: &Domain,
    ) -> Result<Domain, OrmError> {
        HierarchyResolver::resolve(self, model, domain).await
    }

    /// Tells the change observers and the policy that records of `model` changed.
    pub(crate) async fn records_changed(&mut self, model: &str) -> Result<(), OrmError> {
        for observer in self.registry.change_observers(model) {
            observer.changed(self, model).await?;
        }
        match self.access_policy.clone() {
            Some(policy) => policy.records_changed(self, model).await,
            None => Ok(()),
        }
    }

    /// Continues the transaction with another registry: modules are being
    /// installed or uninstalled (Odoo reloads its registry the same way).
    pub fn set_registry(&mut self, registry: Arc<Registry>) {
        self.registry = registry;
    }

    pub fn registry(&self) -> &Arc<Registry> {
        &self.registry
    }

    /// Statements executed so far; tests use it as a query budget.
    pub fn query_count(&self) -> u64 {
        self.query_count
    }

    pub async fn commit(self) -> Result<(), OrmError> {
        Ok(self.transaction.commit().await?)
    }

    pub async fn rollback(self) -> Result<(), OrmError> {
        Ok(self.transaction.rollback().await?)
    }

    /// The id of the record an external identifier (`base.group_user`)
    /// names, read as the superuser (Odoo's `env.ref`); an error when it
    /// does not exist.
    pub async fn reference(&mut self, xml_id: &str) -> Result<i64, OrmError> {
        ExternalReference::resolve(self, xml_id, None)
            .await?
            .ok_or_else(|| ExternalReference::unknown(xml_id).into())
    }

    /// The id of the record an external identifier names, `None` when it
    /// does not exist (`env.ref(xml_id, raise_if_not_found=False)`).
    pub async fn reference_optional(&mut self, xml_id: &str) -> Result<Option<i64>, OrmError> {
        ExternalReference::resolve(self, xml_id, None).await
    }

    /// The id of the record of `model` an external identifier names, `None`
    /// when it names none: a report's `report_name` is also the external
    /// identifier of its template view.
    pub async fn reference_in(
        &mut self,
        model: &str,
        xml_id: &str,
    ) -> Result<Option<i64>, OrmError> {
        ExternalReference::resolve(self, xml_id, Some(model)).await
    }

    /// The precision and scale of the model's float and monetary fields
    /// that declare digits, see `DigitsResolver`.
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

    pub async fn search_count(&mut self, model: &str, domain: &Domain) -> Result<i64, OrmError> {
        SearchExecutor::count(self, model, domain, false, None).await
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

    /// Counts like a search with these options (archived records included
    /// or not), up to their `count_limit` when they have one.
    pub async fn search_count_with(
        &mut self,
        model: &str,
        domain: &Domain,
        options: &SearchOptions,
    ) -> Result<i64, OrmError> {
        SearchExecutor::count(
            self,
            model,
            domain,
            options.include_archived,
            options.count_limit,
        )
        .await
    }

    /// Groups by one field (`city`, `date_order:month`) with counts and sums.
    pub async fn read_group(
        &mut self,
        model: &str,
        domain: &Domain,
        group_by: &str,
        aggregates: &[&str],
    ) -> Result<Vec<GroupRow>, OrmError> {
        GroupExecutor::read_group(self, model, domain, group_by, aggregates).await
    }

    /// Display names by id (`rec_name`, or `"<description> #<id>"`), see `DisplayNameResolver`.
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

    /// Records whose `rec_name` contains `query`, as `(id, display name)` pairs.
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

    /// The values computed fields take when `changed_field` changes in a form
    /// holding `values` (without one, the defaults and computed values of a
    /// new record), without writing anything (Odoo's `onchange`), see
    /// `OnchangeExecutor`. The user needs read access to the model.
    pub async fn onchange(
        &mut self,
        model: &str,
        values: FieldValues,
        changed_field: Option<&str>,
    ) -> Result<FieldValues, OrmError> {
        self.check_operation(model, Operation::READ).await?;
        OnchangeExecutor::onchange(self, model, values, changed_field).await
    }

    /// Runs explicit SQL inside the request transaction (for hand-tuned hot paths).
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

    /// Violations of a model's SQL checks refuse the operation with the
    /// message the module declared; anything else stays a database error.
    fn database_error(&self, error: sqlx::Error) -> OrmError {
        let message = match &error {
            sqlx::Error::Database(database_error)
                if database_error.code().as_deref() == Some(Self::CHECK_VIOLATION) =>
            {
                database_error
                    .constraint()
                    .and_then(|constraint| self.registry.check_message(constraint))
                    .map(str::to_owned)
            }
            _ => None,
        };
        match message {
            Some(message) => CrisolError::UserError(message).into(),
            None => OrmError::Database(error),
        }
    }
}
