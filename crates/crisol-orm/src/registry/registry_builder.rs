use std::any::Any;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crisol_core::{
    ConstraintDefinition, CrisolError, ModelDefinition, ModelExtension, ModuleGraph,
};

use super::{
    ChangeObserver, CheckMessages, ConstraintRegistration, DefaultsProvider, DelegationResolver,
    ExtensionRegistration, JobHandler, MethodChainBuilder, MethodOverride, MethodRegistration,
    ModelResolver, ModelSchema, ModuleServices, PrecisionProvider, RecordObserver, Registry,
    RegistryValidator, RelatedResolver, SignInObserver, TriggerIndex, ViewProcessor,
};
use crate::{MethodDefinition, MethodHandler, Module, ModuleRoute};

#[derive(Default)]
pub struct RegistryBuilder {
    current_module: String,
    models: BTreeMap<String, ModelSchema>,
    abstract_models: BTreeMap<String, ModelSchema>,
    extensions: Vec<ExtensionRegistration>,
    methods: Vec<MethodRegistration>,
    overrides: Vec<MethodOverride>,
    constraints: Vec<ConstraintRegistration>,
    defaults_providers: Vec<Arc<dyn DefaultsProvider>>,
    change_observers: Vec<Arc<dyn ChangeObserver>>,
    record_observers: Vec<Arc<dyn RecordObserver>>,
    view_processors: Vec<Arc<dyn ViewProcessor>>,
    sign_in_observers: Vec<Arc<dyn SignInObserver>>,
    precision_provider: Option<Arc<dyn PrecisionProvider>>,
    routes: Vec<Arc<dyn ModuleRoute>>,
    job_handlers: BTreeMap<String, Arc<dyn JobHandler>>,
    services: ModuleServices,
    errors: Vec<CrisolError>,
}

impl RegistryBuilder {
    pub fn build(available: &[&dyn Module], requested: &[String]) -> Result<Registry, CrisolError> {
        let graph = ModuleGraph::new(available.iter().map(|module| module.manifest()));
        let order = graph.load_order(&graph.closure(requested)?)?;
        let modules: HashMap<String, &dyn Module> = available
            .iter()
            .map(|module| (module.manifest().name, *module))
            .collect();
        let mut builder = Self::default();
        for name in &order {
            builder.current_module = name.clone();
            modules[name].register(&mut builder);
        }
        let mut registry = builder.finish(order)?;
        registry.available_modules = available.iter().map(|module| module.manifest()).collect();
        Ok(registry)
    }

    pub fn report_error(&mut self, error: CrisolError) {
        self.errors.push(error);
    }

    pub fn model(&mut self, definition: ModelDefinition) {
        if self.models.contains_key(&definition.name)
            || self.abstract_models.contains_key(&definition.name)
        {
            self.errors.push(CrisolError::InvalidDefinition(format!(
                "model `{}` is declared twice",
                definition.name
            )));
            return;
        }
        let schema = ModelSchema::from_definition(definition, &self.current_module);
        if schema.abstract_model {
            self.abstract_models.insert(schema.name.clone(), schema);
        } else {
            self.models.insert(schema.name.clone(), schema);
        }
    }

    pub fn extend(&mut self, extension: ModelExtension) {
        self.extensions.push(ExtensionRegistration {
            module: self.current_module.clone(),
            extension,
        });
    }

    pub fn method(&mut self, model: &str, method: &str, definition: MethodDefinition) {
        self.methods.push(MethodRegistration {
            module: self.current_module.clone(),
            model: model.to_owned(),
            method: method.to_owned(),
            definition,
        });
    }

    pub fn override_method(&mut self, model: &str, method: &str, handler: Arc<dyn MethodHandler>) {
        self.overrides.push(MethodOverride {
            module: self.current_module.clone(),
            model: model.to_owned(),
            method: method.to_owned(),
            handler,
        });
    }

    pub fn constraint(&mut self, model: &str, constraint: ConstraintDefinition) {
        self.constraints.push(ConstraintRegistration {
            model: model.to_owned(),
            constraint,
        });
    }

    pub fn change_observer(&mut self, observer: Arc<dyn ChangeObserver>) {
        self.change_observers.push(observer);
    }

    pub fn record_observer(&mut self, observer: Arc<dyn RecordObserver>) {
        self.record_observers.push(observer);
    }

    pub fn sign_in_observer(&mut self, observer: Arc<dyn SignInObserver>) {
        self.sign_in_observers.push(observer);
    }

    pub fn view_processor(&mut self, processor: Arc<dyn ViewProcessor>) {
        self.view_processors.push(processor);
    }

    pub fn route(&mut self, route: impl ModuleRoute + 'static) {
        let taken = self
            .routes
            .iter()
            .any(|existing| existing.method() == route.method() && existing.path() == route.path());
        if taken {
            self.errors.push(CrisolError::InvalidDefinition(format!(
                "the route {:?} {} is registered twice",
                route.method(),
                route.path()
            )));
            return;
        }
        self.routes.push(Arc::new(route));
    }

    pub fn precision_provider(&mut self, provider: Arc<dyn PrecisionProvider>) {
        self.precision_provider = Some(provider);
    }

    pub fn provide<T: Any + Send + Sync>(&mut self, service: T) {
        self.services.provide(service);
    }

    pub fn contribute<T: Any + Send + Sync>(&mut self, item: T) {
        self.services.contribute(item);
    }

    pub fn defaults_provider(&mut self, provider: Arc<dyn DefaultsProvider>) {
        self.defaults_providers.push(provider);
    }

    pub fn job(&mut self, handler: impl JobHandler + 'static) {
        let handler: Arc<dyn JobHandler> = Arc::new(handler);
        let name = handler.name().to_owned();
        let name = name.as_str();
        let prefix = format!("{}.", self.current_module);
        if !name.starts_with(&prefix) || name.len() == prefix.len() {
            self.errors.push(CrisolError::InvalidDefinition(format!(
                "job handler `{name}` must be named `{prefix}<name>`"
            )));
            return;
        }
        if self.job_handlers.contains_key(name) {
            self.errors.push(CrisolError::InvalidDefinition(format!(
                "job handler `{name}` is registered twice"
            )));
            return;
        }
        self.job_handlers.insert(name.to_owned(), handler);
    }

    fn change_observers_by_model(
        models: &BTreeMap<String, ModelSchema>,
        observers: Vec<Arc<dyn ChangeObserver>>,
    ) -> HashMap<String, Vec<Arc<dyn ChangeObserver>>> {
        models
            .keys()
            .map(|model| {
                let watching = observers
                    .iter()
                    .filter(|observer| observer.models().contains(&model.as_str()))
                    .cloned()
                    .collect();
                (model.clone(), watching)
            })
            .collect()
    }

    fn record_observers_by_model(
        models: &BTreeMap<String, ModelSchema>,
        observers: Vec<Arc<dyn RecordObserver>>,
    ) -> HashMap<String, Vec<Arc<dyn RecordObserver>>> {
        models
            .values()
            .map(|schema| {
                let observing = observers
                    .iter()
                    .filter(|observer| observer.observes(schema))
                    .cloned()
                    .collect();
                (schema.name.clone(), observing)
            })
            .collect()
    }

    fn finish(mut self, order: Vec<String>) -> Result<Registry, CrisolError> {
        if let Some(error) = self.errors.pop() {
            return Err(error);
        }
        let mut resolver = ModelResolver {
            models: self.models,
            abstract_models: self.abstract_models,
        };
        resolver.apply_extensions(self.extensions)?;
        resolver.apply_mixins()?;
        resolver.apply_constraints(self.constraints)?;
        let ModelResolver {
            mut models,
            abstract_models,
        } = resolver;
        DelegationResolver::resolve(&mut models)?;
        RegistryValidator::validate_relations(&models)?;
        RelatedResolver::resolve(&mut models)?;
        ModelResolver::resolve_record_names(&mut models)?;
        ModelResolver::resolve_currency_fields(&mut models);
        RegistryValidator::validate_models(&models)?;
        let check_messages = CheckMessages::of(&models)?;
        let triggers = TriggerIndex::build(&models)?;
        let methods =
            MethodChainBuilder::build(&models, &abstract_models, self.methods, self.overrides)?;
        RegistryValidator::validate_methods(&models, &methods)?;
        let change_observers = Self::change_observers_by_model(&models, self.change_observers);
        let record_observers = Self::record_observers_by_model(&models, self.record_observers);
        Ok(Registry {
            models,
            methods,
            aggregate_triggers: triggers.aggregate_triggers,
            related_triggers: triggers.related_triggers,
            check_messages,
            defaults_providers: self.defaults_providers,
            change_observers,
            record_observers,
            view_processors: self.view_processors,
            sign_in_observers: self.sign_in_observers,
            precision_provider: self.precision_provider,
            routes: self.routes,
            job_handlers: self.job_handlers,
            services: self.services,
            module_order: order,
            available_modules: Vec::new(),
        })
    }
}
