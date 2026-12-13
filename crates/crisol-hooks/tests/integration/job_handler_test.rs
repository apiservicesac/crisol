use crisol_core::{BoxFuture, CrisolError, ModuleManifest};
use crisol_hooks::{JobHandler, JobHandlers, JobRun};
use crisol_orm::{Environment, Module, OrmError, RegistryBuilder};

struct NothingToDo {
    name: &'static str,
}

impl JobHandler for NothingToDo {
    fn name(&self) -> &str {
        self.name
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = (environment, job);
        Box::pin(async { Ok(()) })
    }
}

struct CleanupHandler;

impl JobHandler for CleanupHandler {
    fn name(&self) -> &str {
        "stock.cleanup"
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = (environment, job);
        Box::pin(async { Ok(()) })
    }

    fn autovacuum(&self) -> bool {
        true
    }
}

struct HandlersModule {
    names: Vec<&'static str>,
}

impl Module for HandlersModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("stock", "1.0.0", "Stock")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        for name in &self.names {
            JobHandlers::register(registry, NothingToDo { name });
        }
        JobHandlers::register(registry, CleanupHandler);
    }
}

fn build(names: Vec<&'static str>) -> Result<crisol_orm::Registry, CrisolError> {
    RegistryBuilder::build(&[&HandlersModule { names }], &["stock".to_owned()])
}

#[test]
fn modules_register_job_handlers_by_name() {
    let registry = build(vec!["stock.recompute_forecast"]).unwrap();
    assert!(JobHandlers::find(&registry, "stock.recompute_forecast").is_some());
    assert!(JobHandlers::find(&registry, "stock.unknown").is_none());
    let handlers: Vec<(&str, bool)> = JobHandlers::of(&registry)
        .into_iter()
        .map(|handler| (handler.name(), handler.autovacuum()))
        .collect();
    assert_eq!(
        handlers,
        [("stock.cleanup", true), ("stock.recompute_forecast", false)]
    );
}

#[test]
fn handler_names_start_with_their_module_and_are_unique() {
    for names in [
        vec!["sale.send_quotation"],
        vec!["stock."],
        vec!["recompute"],
        vec!["stock.recompute", "stock.recompute"],
    ] {
        assert!(
            matches!(build(names.clone()), Err(CrisolError::InvalidDefinition(_))),
            "{names:?} is refused"
        );
    }
}
