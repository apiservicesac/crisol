use crisol_core::{FieldDefinition, ModelDefinition, ModuleManifest};
use crisol_hooks::JobHandlers;
use crisol_orm::{Module, RegistryBuilder};

use super::{FailingJob, GuardedJob, PanickingJob, RecordingJob, SleepingJob};

pub(crate) struct JobsTestModule;

impl JobsTestModule {
    pub(crate) const NAME: &'static str = "jobs_test";
    pub(crate) const RUN_MODEL: &'static str = "jobs_test.run";
    pub(crate) const RECORD: &'static str = "jobs_test.record";
    pub(crate) const GUARDED: &'static str = "jobs_test.guarded";
    pub(crate) const FAIL: &'static str = "jobs_test.fail";
    pub(crate) const SLEEP: &'static str = "jobs_test.sleep";
    pub(crate) const PANIC: &'static str = "jobs_test.panic";
}

impl Module for JobsTestModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(Self::NAME, "1.0.0", "Job handlers for tests").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new(Self::RUN_MODEL, "Job run")
                .field(FieldDefinition::integer("job_id"))
                .field(FieldDefinition::integer("attempt")),
        );
        JobHandlers::register(registry, RecordingJob);
        JobHandlers::register(registry, GuardedJob);
        JobHandlers::register(registry, FailingJob);
        JobHandlers::register(registry, SleepingJob);
        JobHandlers::register(registry, PanickingJob);
    }
}
