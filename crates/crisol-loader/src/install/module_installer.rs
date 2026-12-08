use std::collections::HashMap;

use crisol_orm::{Environment, Module, SchemaSynchronizer};

use crate::{
    DataFileLoader, ExternalIdentifierRenamer, InstallReport, LanguageInstaller, LoadedIdentifiers,
    LoaderError, MigrationRunner, ModelReflector, ModuleRecorder, OrphanCleaner,
    TranslationCatalog, TranslationOverwrite,
};

/// Installs or updates the registry's modules in one transaction: the
/// `pre` steps of the updated modules' migrations (`MigrationRunner`), schema,
/// model reflection (`ir.model`, `ir.model.fields`), `ir.module.module`
/// rows (the available modules not installed too, as `uninstalled`), the
/// external identifiers the modules renamed (`ExternalIdentifierRenamer`),
/// then for each module in dependency order its data files and its terms in
/// every active language and the `post` steps of its migrations. A language a module
/// activates also gets the terms of the modules loaded before it. Records
/// the modules no longer ship are deleted at the end (`OrphanCleaner`).
pub struct ModuleInstaller;

impl ModuleInstaller {
    pub async fn install(
        environment: &mut Environment,
        available: &[&dyn Module],
    ) -> Result<InstallReport, LoaderError> {
        let modules: HashMap<String, &dyn Module> = available
            .iter()
            .map(|module| (module.manifest().name, *module))
            .collect();
        let order = environment.registry().module_order().to_vec();
        let migrations = MigrationRunner::read(environment).await?;
        let mut migrations_run = 0;
        for name in &order {
            if let Some(module) = modules.get(name) {
                migrations_run += migrations.pre(environment, *module).await?;
            }
        }
        let mut report = InstallReport {
            schema: SchemaSynchronizer::synchronize(environment).await?,
            migrations_run,
            ..InstallReport::default()
        };
        ModelReflector::reflect(environment, &mut report).await?;
        let catalog = TranslationCatalog::from_modules(available)?;
        let mut languages = LanguageInstaller::active_codes(environment).await?;
        let mut loaded = LoadedIdentifiers::new();
        for name in &order {
            if let Some(module) = modules.get(name) {
                for file in module.renamed_identifiers() {
                    let renames = ExternalIdentifierRenamer::read(name, &file)?;
                    report.identifiers_renamed +=
                        ExternalIdentifierRenamer::rename(environment, &renames).await?;
                }
            }
        }
        for name in order {
            let module = modules
                .get(&name)
                .ok_or_else(|| LoaderError::UnknownExternalIdentifier(name.clone()))?;
            ModuleRecorder::record(environment, &module.manifest(), &mut loaded).await?;
            for file in module.data_files() {
                let (created, updated) =
                    DataFileLoader::load(environment, &name, &file, &mut loaded).await?;
                report.records_created += created;
                report.records_updated += updated;
            }
            let active = LanguageInstaller::active_codes(environment).await?;
            let activated: Vec<String> = active
                .iter()
                .filter(|code| !languages.contains(code))
                .cloned()
                .collect();
            LanguageInstaller::load_terms(
                environment,
                &catalog,
                &report.modules,
                &activated,
                TranslationOverwrite::UpdatableRecords,
            )
            .await?;
            LanguageInstaller::load_terms(
                environment,
                &catalog,
                std::slice::from_ref(&name),
                &active,
                TranslationOverwrite::UpdatableRecords,
            )
            .await?;
            migrations.post(environment, *module).await?;
            languages = active;
            report.modules.push(name);
        }
        for module in available
            .iter()
            .filter(|module| !report.modules.contains(&module.manifest().name))
        {
            ModuleRecorder::record_available(environment, &module.manifest(), &mut loaded).await?;
        }
        let modules = report.modules.clone();
        OrphanCleaner::clean(environment, &modules, &loaded, &mut report).await?;
        Ok(report)
    }
}
