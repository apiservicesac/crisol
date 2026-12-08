use crisol_core::{FieldDefinition, ModelDefinition, ModuleManifest};
use crisol_orm::{Module, RegistryBuilder};

use super::{FailingJob, GuardedJob, PanickingJob, RecordingJob, SleepingJob};

/// A module with job handlers to test the queue: `jobs_test.record` writes
/// a `jobs_test.run` row per run, `jobs_test.guarded` too with the job
/// user's permissions, `jobs_test.fail` always fails and `jobs_test.sleep`
/// waits `{"milliseconds": n}` before recording its run, and
/// `jobs_test.panic` panics.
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
        registry.job(RecordingJob);
        registry.job(GuardedJob);
        registry.job(FailingJob);
        registry.job(SleepingJob);
        registry.job(PanickingJob);
    }
}
