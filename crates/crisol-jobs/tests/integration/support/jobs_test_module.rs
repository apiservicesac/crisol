use std::sync::Arc;

use crisol_core::{FieldDefinition, ModelDefinition, ModuleManifest};
use crisol_orm::{Module, RegistryBuilder};

use super::{FailingJob, GuardedJob, RecordingJob, SleepingJob};

/// A module with job handlers to test the queue: `jobs_test.record` writes
/// a `jobs_test.run` row per run, `jobs_test.guarded` too with the job
/// user's permissions, `jobs_test.fail` always fails and `jobs_test.sleep`
/// waits `{"milliseconds": n}` before recording its run.
pub struct JobsTestModule;

impl JobsTestModule {
    pub const NAME: &'static str = "jobs_test";
    pub const RUN_MODEL: &'static str = "jobs_test.run";
    pub const RECORD: &'static str = "jobs_test.record";
    pub const GUARDED: &'static str = "jobs_test.guarded";
    pub const FAIL: &'static str = "jobs_test.fail";
    pub const SLEEP: &'static str = "jobs_test.sleep";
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
        registry.job_handler(Self::RECORD, Arc::new(RecordingJob));
        registry.job_handler(Self::GUARDED, Arc::new(GuardedJob));
        registry.job_handler(Self::FAIL, Arc::new(FailingJob));
        registry.job_handler(Self::SLEEP, Arc::new(SleepingJob));
    }
}
