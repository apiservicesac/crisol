use std::collections::HashMap;
use std::sync::Arc;

use crisol_core::{BoxFuture, CodeTerm, CrisolError, Domain, FieldValues};
use sqlx::postgres::{PgPool, PgRow};
use sqlx::{AssertSqlSafe, Postgres, Transaction};

use super::{
    EnvironmentServices, ExternalReference, LanguageLoader, MessageTranslator, SearchOptions,
};
use crate::access::{
    AccessPolicy, AccessRule, FieldAccess, FieldAccessLevel, Operation, RecordGuard,
};
use crate::records::{
    CreateExecutor, DisplayNameResolver, GroupExecutor, HierarchyResolver, OnchangeExecutor,
    SearchExecutor,
};
use crate::sql::{SqlStatement, TranslatedText};
use crate::{AttachmentStore, GroupRow, OrmError, PdfEngine, RecordSet, Registry};

/// Everything one request works with: the registry, one short database
/// transaction, the user and the companies they may see.
pub struct Environment {
    registry: Arc<Registry>,
    transaction: Transaction<'static, Postgres>,
    user_id: Option<i64>,
    company_ids: Vec<i64>,
    company_id: Option<i64>,
    timezone: Option<String>,
    language: String,
    session_id: Option<i64>,
    attachment_store: Option<Arc<dyn AttachmentStore>>,
    pdf_engine: Option<Arc<dyn PdfEngine>>,
    access_policy: Option<Arc<dyn AccessPolicy>>,
    translator: Option<Arc<dyn MessageTranslator>>,
    language_loader: Option<Arc<dyn LanguageLoader>>,
    sudo_depth: u32,
    active_test: bool,
    installing: bool,
    query_count: u64,
}

impl Environment {
    /// PostgreSQL's SQLSTATE for a violated `CHECK` constraint.
    pub const CHECK_VIOLATION: &'static str = "23514";

    pub async fn begin(registry: Arc<Registry>, pool: &PgPool) -> Result<Self, OrmError> {
        Ok(Self {
            registry,
            transaction: pool.begin().await?,
            user_id: None,
            company_ids: Vec::new(),
            company_id: None,
            timezone: None,
            language: TranslatedText::SOURCE_LANGUAGE.to_owned(),
            session_id: None,
            attachment_store: None,
            pdf_engine: None,
            access_policy: None,
            translator: None,
            language_loader: None,
            sudo_depth: 0,
            active_test: true,
            installing: false,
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
        environment.attachment_store = services.attachment_store.clone();
        environment.pdf_engine = services.pdf_engine.clone();
        environment.translator = services.translator.clone();
        environment.language_loader = services.language_loader.clone();
        Ok(environment)
    }

    pub fn with_user(mut self, user_id: i64) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn with_companies(mut self, company_ids: Vec<i64>) -> Self {
        self.company_ids = company_ids;
        self
    }

    /// The user's IANA timezone (`America/Lima`, `Europe/Madrid`); dates such
    /// as `default_today` follow it. Without one, UTC applies.
    pub fn with_timezone(mut self, timezone: &str) -> Self {
        self.timezone = Some(timezone.to_owned());
        self
    }

    /// Odoo's `active_test` context key: while true (the default), searches
    /// whose domain does not mention `active` leave archived records out;
    /// false (an action's `{'active_test': False}`) shows them as well.
    /// Runs `operation` as module installation (Odoo's `install_mode`):
    /// the records data files create are the modules' own, so observers
    /// that log changes (the audit log) leave them out.
    pub async fn as_installer<T>(&mut self, operation: impl AsyncFnOnce(&mut Self) -> T) -> T {
        let installing = self.installing;
        self.installing = true;
        let result = operation(self).await;
        self.installing = installing;
        result
    }

    /// Whether modules are being installed or updated in this environment.
    pub fn installing(&self) -> bool {
        self.installing
    }

    pub fn set_active_test(&mut self, active_test: bool) {
        self.active_test = active_test;
    }

    pub fn active_test(&self) -> bool {
        self.active_test
    }

    pub fn timezone(&self) -> Option<&str> {
        self.timezone.as_deref()
    }

    /// The interactive session (`auth.session` id) the request runs in, as
    /// Odoo's `request.session`; requests with an API key have none.
    pub fn with_session(mut self, session_id: i64) -> Self {
        self.session_id = Some(session_id);
        self
    }

    pub fn session_id(&self) -> Option<i64> {
        self.session_id
    }

    /// The language of translatable fields (`es_PE`); `en_US` by default.
    pub fn with_language(mut self, language: &str) -> Self {
        self.language = language.to_owned();
        self
    }

    /// Switches the language for the following operations (data loading).
    pub fn set_language(&mut self, language: &str) {
        self.language = language.to_owned();
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    /// Where binary and image fields keep their content.
    /// Translates the messages modules write, see `MessageTranslator`.
    /// What loads the terms of languages turned on, when the process has one.
    pub fn language_loader(&self) -> Option<Arc<dyn LanguageLoader>> {
        self.language_loader.clone()
    }

    pub fn with_translator(mut self, translator: Arc<dyn MessageTranslator>) -> Self {
        self.translator = Some(translator);
        self
    }

    /// A message of a module in the environment's language (its English
    /// source without a translator), Odoo's `_()`.
    pub fn translate(&self, term: &CodeTerm) -> String {
        match &self.translator {
            Some(translator) => translator.translate(term, &self.language),
            None => term.source.to_owned(),
        }
    }

    pub fn with_attachment_store(mut self, store: Arc<dyn AttachmentStore>) -> Self {
        self.attachment_store = Some(store);
        self
    }

    pub fn attachment_store(&self) -> Option<&Arc<dyn AttachmentStore>> {
        self.attachment_store.as_ref()
    }

    /// What turns reports into PDF; without one, reports print as HTML only.
    pub fn with_pdf_engine(mut self, engine: Arc<dyn PdfEngine>) -> Self {
        self.pdf_engine = Some(engine);
        self
    }

    pub fn pdf_engine(&self) -> Option<&Arc<dyn PdfEngine>> {
        self.pdf_engine.as_ref()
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

    /// Hidden and read-only fields, `None` when access is not enforced.
    /// Sensitive fields (password hashes, secrets, tokens) are hidden from
    /// everyone: no read, search, order, grouping or write reaches them
    /// outside `as_superuser`. Fields delegated from an `_inherits` parent
    /// carry the parent's access as well.
    pub fn field_access<'a>(
        &'a mut self,
        model: &'a str,
    ) -> BoxFuture<'a, Result<Option<Arc<FieldAccess>>, OrmError>> {
        Box::pin(async move {
            if !self.enforces_access() {
                return Ok(None);
            }
            let Some(policy) = self.access_policy.clone() else {
                return Ok(None);
            };
            let granted = policy.field_access(self, model).await?;
            let registry = self.registry.clone();
            let Ok(schema) = registry.model(model) else {
                return Ok(Some(granted));
            };
            let mut restrictions: Vec<(&str, FieldAccessLevel)> = schema
                .fields()
                .iter()
                .filter(|field| field.sensitive)
                .map(|field| (field.name.as_str(), FieldAccessLevel::Hidden))
                .collect();
            let mut parent_accesses = Vec::new();
            for delegation in &schema.delegations {
                if let Some(parent_access) = self.field_access(&delegation.parent_model).await? {
                    parent_accesses.push((delegation.link_field.as_str(), parent_access));
                }
            }
            for (link, parent_access) in &parent_accesses {
                for (field_name, level) in parent_access.restricted() {
                    let delegated = schema.field(field_name).is_ok_and(|field| {
                        field.related.as_ref().is_some_and(|related| {
                            related.delegated_through.as_deref() == Some(*link)
                        })
                    });
                    if delegated {
                        restrictions.push((field_name, level));
                    }
                }
            }
            if restrictions.is_empty() {
                return Ok(Some(granted));
            }
            Ok(Some(Arc::new(granted.restricting(restrictions))))
        })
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

    pub fn user_id(&self) -> Option<i64> {
        self.user_id
    }

    pub fn company_ids(&self) -> &[i64] {
        &self.company_ids
    }

    /// The company the user works in now; without one, the first allowed company.
    pub fn with_company(mut self, company_id: i64) -> Self {
        self.company_id = Some(company_id);
        self
    }

    /// The current company (`default_company`), see `with_company`.
    pub fn company_id(&self) -> Option<i64> {
        self.company_id
            .or_else(|| self.company_ids.first().copied())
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

    /// Violations of a model's SQL checks become validation errors with the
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
            Some(message) => CrisolError::Validation(message).into(),
            None => OrmError::Database(error),
        }
    }
}
