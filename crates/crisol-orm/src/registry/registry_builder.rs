use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crisol_core::{
    ComputeSource, ConstraintDefinition, CrisolError, FieldComputation, FieldKind, InverseSource,
    ModelDefinition, ModelExtension, ModuleGraph,
};

use super::{
    AggregateTrigger, ChangeObserver, DefaultsProvider, DelegationResolver, DependencyPath,
    JobHandler, ModelSchema, RecordObserver, Registry, RelatedResolver, RelatedTrigger,
    SignInObserver, ViewProcessor,
};
use crate::access::Operation;
use crate::sql::{ConstraintName, SqlIdentifier};
use crate::{FieldAttachments, MethodChain, MethodDefinition, MethodHandler, MethodLink, Module};

/// Collects what each module registers, in dependency order, and merges it
/// into a `Registry`. This is where Odoo-style inheritance is resolved.
#[derive(Default)]
pub struct RegistryBuilder {
    current_module: String,
    models: BTreeMap<String, ModelSchema>,
    abstract_models: BTreeMap<String, ModelSchema>,
    extensions: Vec<(String, ModelExtension)>,
    definitions: Vec<(String, String, String, MethodDefinition)>,
    overrides: Vec<(String, String, String, Arc<dyn MethodHandler>)>,
    constraints: Vec<(String, ConstraintDefinition)>,
    defaults_providers: Vec<Arc<dyn DefaultsProvider>>,
    change_observers: Vec<Arc<dyn ChangeObserver>>,
    record_observers: Vec<Arc<dyn RecordObserver>>,
    view_processors: Vec<Arc<dyn ViewProcessor>>,
    sign_in_observers: Vec<Arc<dyn SignInObserver>>,
    job_handlers: BTreeMap<String, Arc<dyn JobHandler>>,
    errors: Vec<CrisolError>,
}

impl RegistryBuilder {
    /// Builds the registry for the requested modules among the available ones.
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

    /// Records a problem found while a module registers; `build` returns it.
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
        self.extensions
            .push((self.current_module.clone(), extension));
    }

    pub fn method(&mut self, model: &str, method: &str, definition: MethodDefinition) {
        self.definitions.push((
            self.current_module.clone(),
            model.to_owned(),
            method.to_owned(),
            definition,
        ));
    }

    pub fn override_method(&mut self, model: &str, method: &str, handler: Arc<dyn MethodHandler>) {
        self.overrides.push((
            self.current_module.clone(),
            model.to_owned(),
            method.to_owned(),
            handler,
        ));
    }

    /// Registers a Rust validator on a model declared by this or another module
    /// (what `#[constraint]` in a `#[methods]` block generates).
    pub fn constraint(&mut self, model: &str, constraint: ConstraintDefinition) {
        self.constraints.push((model.to_owned(), constraint));
    }

    /// Adds a source of stored defaults (`ir.default`); later modules win.
    /// Watches changes to some models, see `ChangeObserver`.
    pub fn change_observer(&mut self, observer: Arc<dyn ChangeObserver>) {
        self.change_observers.push(observer);
    }

    /// Observes the records of some models as they are created, written
    /// and deleted, see `RecordObserver`.
    pub fn record_observer(&mut self, observer: Arc<dyn RecordObserver>) {
        self.record_observers.push(observer);
    }

    /// Registers an observer of users signing in.
    pub fn sign_in_observer(&mut self, observer: Arc<dyn SignInObserver>) {
        self.sign_in_observers.push(observer);
    }

    /// Registers a processor of the views sent to the client.
    pub fn view_processor(&mut self, processor: Arc<dyn ViewProcessor>) {
        self.view_processors.push(processor);
    }

    pub fn defaults_provider(&mut self, provider: Arc<dyn DefaultsProvider>) {
        self.defaults_providers.push(provider);
    }

    /// Registers a job handler under its name, which starts with the
    /// module's name and a dot (`base.autovacuum`) and is unique.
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

    fn finish(mut self, order: Vec<String>) -> Result<Registry, CrisolError> {
        if let Some(error) = self.errors.pop() {
            return Err(error);
        }
        self.apply_extensions()?;
        self.apply_mixins()?;
        self.apply_constraints()?;
        DelegationResolver::resolve(&mut self.models)?;
        Self::validate_relations(&self.models)?;
        RelatedResolver::resolve(&mut self.models)?;
        self.resolve_record_names()?;
        Self::validate_constraints(&self.models)?;
        Self::validate_hierarchies(&self.models)?;
        Self::validate_model_references(&self.models)?;
        Self::validate_resized_images(&self.models)?;
        Self::validate_settings_parameters(&self.models)?;
        FieldAttachments::validate(&self.models)?;
        let check_messages = Self::check_messages(&self.models)?;
        let aggregate_triggers = Self::aggregate_triggers(&self.models)?;
        let related_triggers = Self::related_triggers(&self.models)?;
        let methods = self.method_chains()?;
        Self::validate_compute_methods(&self.models, &methods)?;
        Self::validate_onchange_methods(&self.models, &methods)?;
        Ok(Registry {
            models: self.models,
            methods,
            aggregate_triggers,
            related_triggers,
            check_messages,
            defaults_providers: self.defaults_providers,
            change_observers: self.change_observers,
            record_observers: self.record_observers,
            view_processors: self.view_processors,
            sign_in_observers: self.sign_in_observers,
            job_handlers: self.job_handlers,
            module_order: order,
            available_modules: Vec::new(),
        })
    }

    fn apply_extensions(&mut self) -> Result<(), CrisolError> {
        for (module, extension) in std::mem::take(&mut self.extensions) {
            let schema = match self.models.get_mut(&extension.model) {
                Some(schema) => schema,
                None => self
                    .abstract_models
                    .get_mut(&extension.model)
                    .ok_or_else(|| CrisolError::UnknownModel(extension.model.clone()))?,
            };
            for abstract_model in extension.inherit {
                if !schema.inherit.contains(&abstract_model) {
                    schema.inherit.push(abstract_model);
                }
            }
            if !schema.modules.contains(&module) {
                schema.modules.push(module.clone());
            }
            for field in extension.fields {
                schema.add_field_module(&field.name, &module);
                schema.put_field(field);
            }
            for (field_name, sequence) in extension.tracking {
                let mut field = schema.field(&field_name)?.clone();
                field.tracking = Some(sequence);
                schema.put_field(field);
            }
            schema.constraints.extend(extension.constraints);
            schema.checks.extend(extension.checks);
            schema.onchanges.extend(extension.onchanges);
        }
        Ok(())
    }

    /// Gives every model the fields of the abstract models it inherits
    /// (those they inherit first), keeping the fields it declares itself,
    /// and lists them all in its `inherit`.
    fn apply_mixins(&mut self) -> Result<(), CrisolError> {
        let names: Vec<String> = self.abstract_models.keys().cloned().collect();
        for name in &names {
            let resolved = self.resolve_mixin(name, &mut Vec::new())?;
            if let Some(schema) = self.abstract_models.get_mut(name) {
                *schema = resolved;
            }
        }
        for schema in self.models.values_mut() {
            let mut inherit = Vec::new();
            for mixin_name in schema.inherit.clone() {
                let mixin = self
                    .abstract_models
                    .get(&mixin_name)
                    .ok_or_else(|| Self::unknown_mixin(&schema.name, &mixin_name))?;
                Self::take_mixin(schema, mixin);
                for name in mixin.inherit.iter().chain(std::iter::once(&mixin.name)) {
                    if !inherit.contains(name) {
                        inherit.push(name.clone());
                    }
                }
            }
            schema.inherit = inherit;
        }
        Ok(())
    }

    /// An abstract model with the fields of the abstract models it inherits.
    fn resolve_mixin(
        &self,
        name: &str,
        visiting: &mut Vec<String>,
    ) -> Result<ModelSchema, CrisolError> {
        if visiting.iter().any(|visited| visited == name) {
            return Err(CrisolError::InvalidDefinition(format!(
                "abstract model `{name}` inherits itself"
            )));
        }
        visiting.push(name.to_owned());
        let mut schema = self
            .abstract_models
            .get(name)
            .cloned()
            .ok_or_else(|| CrisolError::UnknownModel(name.to_owned()))?;
        let mut inherit = Vec::new();
        for parent_name in schema.inherit.clone() {
            if !self.abstract_models.contains_key(&parent_name) {
                return Err(Self::unknown_mixin(name, &parent_name));
            }
            let parent = self.resolve_mixin(&parent_name, visiting)?;
            Self::take_mixin(&mut schema, &parent);
            for inherited in parent.inherit.iter().chain(std::iter::once(&parent.name)) {
                if !inherit.contains(inherited) {
                    inherit.push(inherited.clone());
                }
            }
        }
        schema.inherit = inherit;
        visiting.pop();
        Ok(schema)
    }

    /// Adds the mixin's fields the model lacks, owned by the modules that
    /// declared them on the mixin.
    fn take_mixin(schema: &mut ModelSchema, mixin: &ModelSchema) {
        for field in mixin.fields() {
            if schema.has_field(&field.name) {
                continue;
            }
            schema.put_field(field.clone());
            for module in mixin.field_modules(&field.name) {
                schema.add_field_module(&field.name, module);
            }
        }
        for module in &mixin.modules {
            if !schema.modules.contains(module) {
                schema.modules.push(module.clone());
            }
        }
    }

    fn unknown_mixin(model: &str, mixin: &str) -> CrisolError {
        CrisolError::InvalidDefinition(format!(
            "{model}: `{mixin}` is not an abstract model it can inherit"
        ))
    }

    fn apply_constraints(&mut self) -> Result<(), CrisolError> {
        for (model, constraint) in std::mem::take(&mut self.constraints) {
            self.models
                .get_mut(&model)
                .ok_or(CrisolError::UnknownModel(model))?
                .constraints
                .push(constraint);
        }
        Ok(())
    }

    fn resolve_record_names(&mut self) -> Result<(), CrisolError> {
        for schema in self.models.values_mut() {
            match &schema.rec_name {
                Some(rec_name) => {
                    let field = schema.field(rec_name)?;
                    if !field.kind.has_column() {
                        return Err(CrisolError::InvalidDefinition(format!(
                            "{}: rec_name `{rec_name}` must be a single-valued field",
                            schema.name
                        )));
                    }
                }
                None if schema.has_field(ModelSchema::NAME) => {
                    schema.rec_name = Some(ModelSchema::NAME.to_owned());
                }
                None => {}
            }
        }
        Ok(())
    }

    /// Computers and inverses given as method names must name methods of
    /// their model.
    fn validate_compute_methods(
        models: &BTreeMap<String, ModelSchema>,
        methods: &HashMap<(String, String), MethodChain>,
    ) -> Result<(), CrisolError> {
        for schema in models.values() {
            for field in schema.fields() {
                let Some(FieldComputation::SameRecord {
                    computer, inverse, ..
                }) = &field.computation
                else {
                    continue;
                };
                let compute_method = match computer {
                    ComputeSource::Method(method) => Some(method),
                    ComputeSource::Function(_) => None,
                };
                let inverse_method = match inverse {
                    Some(InverseSource::Method(method)) => Some(method),
                    _ => None,
                };
                for method in compute_method.into_iter().chain(inverse_method) {
                    if !methods.contains_key(&(schema.name.clone(), method.clone())) {
                        return Err(CrisolError::InvalidDefinition(format!(
                            "{}.{}: the method `{method}` it is computed or inverted by does not exist",
                            schema.name, field.name
                        )));
                    }
                }
            }
        }
        Ok(())
    }

    /// Onchange methods name fields and a method of their model.
    fn validate_onchange_methods(
        models: &BTreeMap<String, ModelSchema>,
        methods: &HashMap<(String, String), MethodChain>,
    ) -> Result<(), CrisolError> {
        for schema in models.values() {
            for onchange in &schema.onchanges {
                for field_name in &onchange.fields {
                    schema.field(field_name)?;
                }
                if !methods.contains_key(&(schema.name.clone(), onchange.method.clone())) {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}: the onchange method `{}` does not exist",
                        schema.name, onchange.method
                    )));
                }
            }
        }
        Ok(())
    }

    fn validate_constraints(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        for schema in models.values() {
            for constraint in &schema.constraints {
                if constraint.fields.is_empty() {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}: constraint `{}` needs at least one field",
                        schema.name, constraint.name
                    )));
                }
                for field_name in &constraint.fields {
                    schema.field(field_name).map_err(|error| {
                        CrisolError::InvalidDefinition(format!(
                            "{}: constraint `{}`: {error}",
                            schema.name, constraint.name
                        ))
                    })?;
                }
            }
        }
        Ok(())
    }

    /// `parent_store` needs a stored many2one to the model itself.
    fn validate_hierarchies(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        for schema in models.values() {
            let Some(parent_name) = &schema.parent_store else {
                continue;
            };
            let parent = schema.field(parent_name)?;
            let points_to_itself = matches!(&parent.kind, FieldKind::Many2one { comodel, .. } if comodel == &schema.name);
            if !points_to_itself || !parent.has_column() {
                return Err(CrisolError::InvalidDefinition(format!(
                    "{}: parent_store needs `{parent_name}` to be a stored many2one to `{}`",
                    schema.name, schema.name
                )));
            }
        }
        Ok(())
    }

    /// A record reference is an integer whose `model_field` is a char field
    /// of the same model.
    fn validate_model_references(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<(), CrisolError> {
        for schema in models.values() {
            for field in schema.fields() {
                let Some(model_field) =
                    field.model_field.as_ref().filter(|_| !field.is_delegated())
                else {
                    continue;
                };
                let names_a_model = schema
                    .field(model_field)
                    .is_ok_and(|named| matches!(named.kind, FieldKind::Char) && named.has_column());
                if !matches!(field.kind, FieldKind::Integer)
                    || !field.has_column()
                    || !names_a_model
                {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}.{}: a record reference is a stored integer whose `model_field` `{model_field}` is a stored char field",
                        schema.name, field.name
                    )));
                }
            }
        }
        Ok(())
    }

    /// A resized image copies an image field of its own model that is not a
    /// resized copy itself.
    fn validate_resized_images(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        for schema in models.values() {
            for field in schema.fields() {
                let Some(source_name) = &field.resized_from else {
                    continue;
                };
                let source_is_image = schema.field(source_name).is_ok_and(|source| {
                    matches!(source.kind, FieldKind::Image { .. })
                        && source.resized_from.is_none()
                        && source.related.is_none()
                });
                if !matches!(field.kind, FieldKind::Image { .. }) || !source_is_image {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}.{}: a resized image needs `{source_name}` to be an image field of the same model",
                        schema.name, field.name
                    )));
                }
            }
        }
        Ok(())
    }

    /// `group` and `implied_group` only make sense on boolean and selection
    /// fields (Odoo's `_valid_field_parameter`).
    fn validate_settings_parameters(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<(), CrisolError> {
        for schema in models.values() {
            for field in schema.fields() {
                let names_groups =
                    field.settings.group.is_some() || field.settings.implied_group.is_some();
                if names_groups
                    && !matches!(field.kind, FieldKind::Boolean | FieldKind::Selection(_))
                {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}.{}: `group` and `implied_group` need a boolean or selection field",
                        schema.name, field.name
                    )));
                }
            }
        }
        Ok(())
    }

    /// Messages of the SQL checks, by the constraint name used in the database.
    fn check_messages(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<HashMap<String, String>, CrisolError> {
        let mut messages = HashMap::new();
        for schema in models.values() {
            for check in &schema.checks {
                SqlIdentifier::quote(&check.name)?;
                messages.insert(
                    ConstraintName::of(&schema.table, &check.name, ConstraintName::CHECK_SUFFIX),
                    check.message.clone(),
                );
            }
        }
        Ok(messages)
    }

    fn validate_relations(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        for schema in models.values() {
            for field in schema
                .fields()
                .iter()
                .filter(|field| field.related.is_none())
            {
                let invalid = |reason: String| {
                    CrisolError::InvalidDefinition(format!(
                        "{}.{}: {reason}",
                        schema.name, field.name
                    ))
                };
                if let Some(comodel) = field.kind.comodel() {
                    let target = models
                        .get(comodel)
                        .ok_or_else(|| invalid(format!("unknown comodel `{comodel}`")))?;
                    if let FieldKind::One2many { inverse, .. } = &field.kind {
                        let inverse_field = target
                            .field(inverse)
                            .map_err(|error| invalid(error.to_string()))?;
                        if inverse_field.kind.comodel() != Some(schema.name.as_str()) {
                            return Err(invalid(format!(
                                "inverse `{inverse}` must be a many2one to `{}`",
                                schema.name
                            )));
                        }
                    }
                }
                if field.translate {
                    if !matches!(
                        field.kind,
                        FieldKind::Char | FieldKind::Text | FieldKind::Html
                    ) {
                        return Err(invalid(
                            "only char, text and html fields can be translated".to_owned(),
                        ));
                    }
                    if field.is_computed() {
                        return Err(invalid("computed fields cannot be translated".to_owned()));
                    }
                }
                if let Some(FieldComputation::SameRecord { depends, .. }) = &field.computation {
                    for depend in depends {
                        DependencyPath::definition(models, schema, depend)
                            .map_err(|error| invalid(error.to_string()))?;
                    }
                }
            }
        }
        Ok(())
    }

    fn aggregate_triggers(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<HashMap<String, Vec<AggregateTrigger>>, CrisolError> {
        let mut triggers: HashMap<String, Vec<AggregateTrigger>> = HashMap::new();
        for schema in models.values() {
            for field in schema.fields() {
                let Some(FieldComputation::Aggregate(aggregate)) = &field.computation else {
                    continue;
                };
                let relation = schema.field(&aggregate.relation_field)?;
                let FieldKind::One2many { comodel, inverse } = &relation.kind else {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}.{}: aggregates need a one2many, `{}` is not one",
                        schema.name, field.name, aggregate.relation_field
                    )));
                };
                if let Some(target) = &aggregate.target_field {
                    models[comodel].field(target)?;
                }
                triggers
                    .entry(comodel.clone())
                    .or_default()
                    .push(AggregateTrigger {
                        parent_model: schema.name.clone(),
                        parent_field: field.name.clone(),
                        child_model: comodel.clone(),
                        inverse_field: inverse.clone(),
                        function: aggregate.function,
                        target_field: aggregate.target_field.clone(),
                    });
            }
        }
        Ok(triggers)
    }

    /// For every stored related field, one trigger per hop of its path.
    fn related_triggers(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<HashMap<String, Vec<RelatedTrigger>>, CrisolError> {
        let mut triggers: HashMap<String, Vec<RelatedTrigger>> = HashMap::new();
        for schema in models.values() {
            for field in schema.fields() {
                let Some(related) = field.related.as_ref().filter(|related| related.stored) else {
                    continue;
                };
                let mut current = schema;
                for (hop, watched_field) in related.path.iter().enumerate() {
                    triggers
                        .entry(current.name.clone())
                        .or_default()
                        .push(RelatedTrigger {
                            watched_model: current.name.clone(),
                            watched_field: watched_field.clone(),
                            model: schema.name.clone(),
                            field: field.name.clone(),
                            hop,
                        });
                    if let Some(comodel) = current.field(watched_field)?.kind.comodel() {
                        current = models
                            .get(comodel)
                            .ok_or_else(|| CrisolError::UnknownModel(comodel.to_owned()))?;
                    }
                }
            }
        }
        Ok(triggers)
    }

    fn method_chains(&mut self) -> Result<HashMap<(String, String), MethodChain>, CrisolError> {
        let mut chains: HashMap<(String, String), (MethodDefinition, Vec<MethodLink>)> =
            HashMap::new();
        for (module, model, method, definition) in std::mem::take(&mut self.definitions) {
            if !self.models.contains_key(&model) && !self.abstract_models.contains_key(&model) {
                return Err(CrisolError::UnknownModel(model));
            }
            if let Some(permission) = &definition.permission
                && Operation::from_permission(&model, permission).is_none()
            {
                return Err(CrisolError::InvalidDefinition(format!(
                    "method `{model}.{method}`: the permission `{permission}` must be `{model}.<operation>`"
                )));
            }
            let link = MethodLink {
                module,
                handler: definition.handler.clone(),
            };
            if chains
                .insert((model.clone(), method.clone()), (definition, vec![link]))
                .is_some()
            {
                return Err(CrisolError::InvalidDefinition(format!(
                    "method `{model}.{method}` is declared twice"
                )));
            }
        }
        let (mixin_overrides, model_overrides): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.overrides)
                .into_iter()
                .partition(|(_, model, _, _)| self.abstract_models.contains_key(model));
        for (module, model, method, handler) in mixin_overrides {
            Self::push_override(&mut chains, module, model, method, handler)?;
        }
        self.inherit_methods(&mut chains);
        for (module, model, method, handler) in model_overrides {
            Self::push_override(&mut chains, module, model, method, handler)?;
        }
        Ok(chains
            .into_iter()
            .filter(|((model, _), _)| self.models.contains_key(model))
            .map(|((model, method), (definition, links))| {
                let chain = MethodChain::new(
                    &model,
                    &method,
                    definition.exposure,
                    &definition.description,
                    links,
                )
                .with_permission(Self::own_permission(&model, definition.permission));
                ((model, method), chain)
            })
            .collect())
    }

    /// Gives every model the methods of the abstract models it inherits,
    /// unless it declares a method of the same name itself.
    fn inherit_methods(
        &self,
        chains: &mut HashMap<(String, String), (MethodDefinition, Vec<MethodLink>)>,
    ) {
        for schema in self.models.values() {
            for mixin in &schema.inherit {
                let inherited: Vec<(String, (MethodDefinition, Vec<MethodLink>))> = chains
                    .iter()
                    .filter(|((model, _), _)| model == mixin)
                    .map(|((_, method), chain)| (method.clone(), chain.clone()))
                    .collect();
                for (method, chain) in inherited {
                    chains.entry((schema.name.clone(), method)).or_insert(chain);
                }
            }
        }
    }

    fn push_override(
        chains: &mut HashMap<(String, String), (MethodDefinition, Vec<MethodLink>)>,
        module: String,
        model: String,
        method: String,
        handler: Arc<dyn MethodHandler>,
    ) -> Result<(), CrisolError> {
        let (_, links) = chains
            .get_mut(&(model.clone(), method.clone()))
            .ok_or(CrisolError::UnknownMethod { model, method })?;
        links.push(MethodLink { module, handler });
        Ok(())
    }

    /// A named permission declared on an abstract model (`mail.thread.post`)
    /// becomes the same operation of each model inheriting it.
    fn own_permission(model: &str, permission: Option<String>) -> Option<String> {
        let permission = permission?;
        let operation = permission.rsplit('.').next().unwrap_or_default();
        Some(format!("{model}.{operation}"))
    }
}
