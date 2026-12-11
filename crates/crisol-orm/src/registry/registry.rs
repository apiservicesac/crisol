use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crisol_core::{CrisolError, ModuleManifest};

use super::{
    AggregateTrigger, ChangeObserver, DefaultsProvider, JobHandler, ModelSchema, PrecisionProvider,
    RecordObserver, RelatedTrigger, SignInObserver, ViewProcessor,
};
use crate::{MethodChain, ModuleRoute, RouteMethod};

/// Every model, method chain and trigger of one set of installed modules.
/// Built once per set and shared behind an `Arc` by every request; a module
/// install or upgrade builds a new one.
pub struct Registry {
    pub(crate) models: BTreeMap<String, ModelSchema>,
    pub(crate) methods: HashMap<(String, String), MethodChain>,
    pub(crate) aggregate_triggers: HashMap<String, Vec<AggregateTrigger>>,
    /// Stored related fields to refresh, by the model whose change they copy.
    pub(crate) related_triggers: HashMap<String, Vec<RelatedTrigger>>,
    /// Message of each SQL check, by its constraint name in the database.
    pub(crate) check_messages: HashMap<String, String>,
    pub(crate) defaults_providers: Vec<Arc<dyn DefaultsProvider>>,
    pub(crate) change_observers: Vec<Arc<dyn ChangeObserver>>,
    pub(crate) record_observers: Vec<Arc<dyn RecordObserver>>,
    pub(crate) view_processors: Vec<Arc<dyn ViewProcessor>>,
    pub(crate) sign_in_observers: Vec<Arc<dyn SignInObserver>>,
    pub(crate) precision_provider: Option<Arc<dyn PrecisionProvider>>,
    pub(crate) routes: Vec<Arc<dyn ModuleRoute>>,
    /// Job handlers by name (`base.autovacuum`).
    pub(crate) job_handlers: BTreeMap<String, Arc<dyn JobHandler>>,
    pub(crate) module_order: Vec<String>,
    pub(crate) available_modules: Vec<ModuleManifest>,
}

impl Registry {
    pub fn model(&self, name: &str) -> Result<&ModelSchema, CrisolError> {
        self.models
            .get(name)
            .ok_or_else(|| CrisolError::UnknownModel(name.to_owned()))
    }

    pub fn models(&self) -> impl Iterator<Item = &ModelSchema> {
        self.models.values()
    }

    pub fn method(&self, model: &str, method: &str) -> Result<&MethodChain, CrisolError> {
        self.methods
            .get(&(model.to_owned(), method.to_owned()))
            .ok_or_else(|| CrisolError::UnknownMethod {
                model: model.to_owned(),
                method: method.to_owned(),
            })
    }

    pub fn methods_of<'a>(&'a self, model: &'a str) -> impl Iterator<Item = &'a MethodChain> {
        self.methods
            .values()
            .filter(move |chain| chain.model == model)
    }

    /// Aggregates of parent models that depend on this child model.
    pub(crate) fn aggregate_triggers(&self, child_model: &str) -> &[AggregateTrigger] {
        self.aggregate_triggers
            .get(child_model)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Stored related fields that copy a field of this model.
    pub(crate) fn related_triggers(&self, watched_model: &str) -> &[RelatedTrigger] {
        self.related_triggers
            .get(watched_model)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// The validation message of a SQL check, from the violated constraint's name.
    pub(crate) fn check_message(&self, constraint_name: &str) -> Option<&str> {
        self.check_messages.get(constraint_name).map(String::as_str)
    }

    /// The observers watching a model.
    pub(crate) fn change_observers(&self, model: &str) -> Vec<Arc<dyn ChangeObserver>> {
        self.change_observers
            .iter()
            .filter(|observer| observer.models().contains(&model))
            .cloned()
            .collect()
    }

    /// The record observers of a model, in module order.
    pub(crate) fn record_observers(&self, model: &str) -> Vec<Arc<dyn RecordObserver>> {
        let Ok(schema) = self.model(model) else {
            return Vec::new();
        };
        self.record_observers
            .iter()
            .filter(|observer| observer.observes(schema))
            .cloned()
            .collect()
    }

    /// The observers of users signing in, in module order.
    pub fn sign_in_observers(&self) -> &[Arc<dyn SignInObserver>] {
        &self.sign_in_observers
    }

    /// The route of a method and path, among the modules' routes.
    pub fn route(&self, method: RouteMethod, path: &str) -> Option<&Arc<dyn ModuleRoute>> {
        self.routes
            .iter()
            .find(|route| route.method() == method && route.path() == path)
    }

    /// Every route of the installed modules, in module order.
    pub fn routes(&self) -> &[Arc<dyn ModuleRoute>] {
        &self.routes
    }

    /// What reads the digits of named decimal precisions, when a module registers one.
    pub fn precision_provider(&self) -> Option<&Arc<dyn PrecisionProvider>> {
        self.precision_provider.as_ref()
    }

    /// The view processors, in module order.
    pub fn view_processors(&self) -> &[Arc<dyn ViewProcessor>] {
        &self.view_processors
    }

    /// Sources of stored defaults, in module order.
    pub(crate) fn defaults_providers(&self) -> &[Arc<dyn DefaultsProvider>] {
        &self.defaults_providers
    }

    /// The job handler registered under a name.
    pub fn job_handler(&self, name: &str) -> Option<&Arc<dyn JobHandler>> {
        self.job_handlers.get(name)
    }

    /// Every job handler with its name, by name.
    pub fn job_handlers(&self) -> impl Iterator<Item = (&str, &Arc<dyn JobHandler>)> {
        self.job_handlers
            .iter()
            .map(|(name, handler)| (name.as_str(), handler))
    }

    /// The manifests of every module the binary offers, installed or not.
    pub fn available_modules(&self) -> &[ModuleManifest] {
        &self.available_modules
    }

    pub fn module_order(&self) -> &[String] {
        &self.module_order
    }
}
