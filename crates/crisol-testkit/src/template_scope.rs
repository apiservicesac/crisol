use std::panic::Location;
use std::path::Path;

use crisol_orm::Module;

use crate::source_fingerprint::SourceFingerprint;

/// The sources a template's content follows, which name its fingerprint.
pub(crate) enum TemplateScope {
    /// Workspace modules installed by the testkit: the build sources alone,
    /// so every crate shares the template.
    BuildSources,
    /// A template built by test code (a build closure, modules a test
    /// defines): the build sources and the crate of that code.
    CallerCrate(&'static Location<'static>),
}

impl TemplateScope {
    /// The scope of a template installing `modules`, asked for at `caller`.
    pub(crate) fn of_modules(
        modules: &[&dyn Module],
        caller: &'static Location<'static>,
        sources: &SourceFingerprint,
    ) -> Self {
        let workspace_modules = modules
            .iter()
            .all(|module| sources.covers_module(&module.manifest().name));
        if workspace_modules {
            Self::BuildSources
        } else {
            Self::CallerCrate(caller)
        }
    }

    pub(crate) fn fingerprint<'sources>(
        &self,
        sources: &'sources SourceFingerprint,
    ) -> &'sources str {
        match self {
            Self::BuildSources => sources.build_sources(),
            Self::CallerCrate(caller) => sources.of_crate_holding(Path::new(caller.file())),
        }
    }
}
