use std::any::Any;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use crisol_core::{CrisolError, ModuleManifest};

use super::{
    AggregateTrigger, ChangeObserver, DefaultsProvider, JobHandler, ModelSchema, ModuleServices,
    PrecisionProvider, RecordObserver, RelatedTrigger, ViewProcessor,
};
use crate::access::Operation;
use crate::{MethodChain, ModuleRoute, RouteMatch, RouteMethod, RoutePath};

pub struct Registry {
    pub(crate) models: BTreeMap<String, ModelSchema>,
    pub(crate) methods: HashMap<String, HashMap<String, Arc<MethodChain>>>,
    pub(crate) aggregate_triggers: HashMap<String, Vec<AggregateTrigger>>,
    pub(crate) related_triggers: HashMap<String, Vec<RelatedTrigger>>,
    pub(crate) check_messages: HashMap<String, String>,
    pub(crate) defaults_providers: Vec<Arc<dyn DefaultsProvider>>,
    pub(crate) change_observers: HashMap<String, Vec<Arc<dyn ChangeObserver>>>,
    pub(crate) record_observers: HashMap<String, Vec<Arc<dyn RecordObserver>>>,
    pub(crate) view_processors: Vec<Arc<dyn ViewProcessor>>,
    pub(crate) precision_provider: Option<Arc<dyn PrecisionProvider>>,
    pub(crate) routes: Vec<Arc<dyn ModuleRoute>>,
    pub(crate) job_handlers: BTreeMap<String, Arc<dyn JobHandler>>,
    pub(crate) services: ModuleServices,
    pub(crate) module_order: Vec<String>,
    pub(crate) available_modules: Vec<ModuleManifest>,
}

impl Registry {
    pub fn model(&self, name: &str) -> Result<&ModelSchema, CrisolError> {
        self.models
            .get(name)
            .ok_or_else(|| CrisolError::UnknownModel(name.to_owned()))
    }

    pub fn service<T: Any>(&self) -> Option<&T> {
        self.services.get::<T>()
    }

    pub fn contributions<T: Any>(&self) -> &[T] {
        self.services.all::<T>()
    }

    pub fn models(&self) -> impl Iterator<Item = &ModelSchema> {
        self.models.values()
    }

    pub fn method(&self, model: &str, method: &str) -> Result<&Arc<MethodChain>, CrisolError> {
        self.methods
            .get(model)
            .and_then(|model_methods| model_methods.get(method))
            .ok_or_else(|| CrisolError::UnknownMethod {
                model: model.to_owned(),
                method: method.to_owned(),
            })
    }

    pub fn methods_of<'a>(&'a self, model: &'a str) -> impl Iterator<Item = &'a MethodChain> {
        self.methods
            .get(model)
            .into_iter()
            .flat_map(HashMap::values)
            .map(Arc::as_ref)
    }

    pub fn operations_of(&self, model: &str) -> Vec<Operation> {
        let named: BTreeSet<Operation> = self
            .methods_of(model)
            .filter_map(|chain| chain.permission.as_ref())
            .map(|permission| permission.operation())
            .filter(|operation| !operation.is_standard())
            .collect();
        Operation::STANDARD.into_iter().chain(named).collect()
    }

    pub(crate) fn aggregate_triggers(&self, child_model: &str) -> &[AggregateTrigger] {
        self.aggregate_triggers
            .get(child_model)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub(crate) fn related_triggers(&self, watched_model: &str) -> &[RelatedTrigger] {
        self.related_triggers
            .get(watched_model)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub(crate) fn check_message(&self, constraint_name: &str) -> Option<&str> {
        self.check_messages.get(constraint_name).map(String::as_str)
    }

    pub(crate) fn change_observers(&self, model: &str) -> &[Arc<dyn ChangeObserver>] {
        self.change_observers
            .get(model)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub(crate) fn record_observers(
        &self,
        model: &str,
    ) -> Result<&[Arc<dyn RecordObserver>], CrisolError> {
        self.model(model)?;
        Ok(self
            .record_observers
            .get(model)
            .map(Vec::as_slice)
            .unwrap_or(&[]))
    }

    pub fn route(&self, method: RouteMethod, path: &str) -> Option<RouteMatch> {
        self.routes.iter().find_map(|route| {
            if route.method() != method {
                return None;
            }
            RoutePath::matches(route.path(), path).map(|path_parameters| RouteMatch {
                route: route.clone(),
                path_parameters,
            })
        })
    }

    pub fn routes(&self) -> &[Arc<dyn ModuleRoute>] {
        &self.routes
    }

    pub fn precision_provider(&self) -> Option<&Arc<dyn PrecisionProvider>> {
        self.precision_provider.as_ref()
    }

    pub fn view_processors(&self) -> &[Arc<dyn ViewProcessor>] {
        &self.view_processors
    }

    pub(crate) fn defaults_providers(&self) -> &[Arc<dyn DefaultsProvider>] {
        &self.defaults_providers
    }

    pub fn job_handler(&self, name: &str) -> Option<&Arc<dyn JobHandler>> {
        self.job_handlers.get(name)
    }

    pub fn job_handlers(&self) -> impl Iterator<Item = (&str, &Arc<dyn JobHandler>)> {
        self.job_handlers
            .iter()
            .map(|(name, handler)| (name.as_str(), handler))
    }

    pub fn available_modules(&self) -> &[ModuleManifest] {
        &self.available_modules
    }

    pub fn module_order(&self) -> &[String] {
        &self.module_order
    }
}
