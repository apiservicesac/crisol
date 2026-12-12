use std::collections::HashMap;
use std::sync::Arc;

use crisol_core::ModuleVersion;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, Module, ModuleMigration, ModuleState};
use sqlx::Row;

use crate::{LoaderError, ModuleRecorder};

pub(crate) struct MigrationRunner {
    installed: HashMap<String, ModuleVersion>,
}

impl MigrationRunner {
    pub(crate) const INSTALLED_STATES: [ModuleState; 3] = [
        ModuleState::Installed,
        ModuleState::ToUpgrade,
        ModuleState::ToRemove,
    ];

    pub(crate) async fn read(environment: &mut Environment) -> Result<Self, LoaderError> {
        let registry = environment.registry().clone();
        let Ok(schema) = registry.model(ModuleRecorder::MODULE_MODEL) else {
            return Ok(Self {
                installed: HashMap::new(),
            });
        };
        let mut parameters = SqlParameters::new();
        let table = parameters.push_text(&schema.table);
        let exists = environment
            .fetch_all(SqlStatement::new(
                format!("SELECT to_regclass({table}) IS NOT NULL"),
                parameters,
            ))
            .await?;
        if !exists.first().is_some_and(|row| row.get::<bool, _>(0)) {
            return Ok(Self {
                installed: HashMap::new(),
            });
        }
        let mut parameters = SqlParameters::new();
        let states: Vec<String> = Self::INSTALLED_STATES
            .iter()
            .map(|state| parameters.push_text(state.code()))
            .collect();
        let sql = format!(
            "SELECT {}, {} FROM {} WHERE {} IN ({})",
            SqlIdentifier::quote("name")?,
            SqlIdentifier::quote("latest_version")?,
            SqlIdentifier::quote(&schema.table)?,
            SqlIdentifier::quote("state")?,
            states.join(", ")
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut installed = HashMap::new();
        for row in rows {
            let name: String = row.try_get(0)?;
            let version: Option<String> = row.try_get(1)?;
            if let Some(version) = version {
                installed.insert(name, ModuleVersion::parse(&version)?);
            }
        }
        Ok(Self { installed })
    }

    pub(crate) async fn pre(
        &self,
        environment: &mut Environment,
        module: &dyn Module,
    ) -> Result<usize, LoaderError> {
        let due = self.due(module)?;
        for migration in &due {
            migration.pre(environment).await?;
        }
        Ok(due.len())
    }

    pub(crate) async fn post(
        &self,
        environment: &mut Environment,
        module: &dyn Module,
    ) -> Result<(), LoaderError> {
        for migration in self.due(module)? {
            migration.post(environment).await?;
        }
        Ok(())
    }

    fn due(&self, module: &dyn Module) -> Result<Vec<Arc<dyn ModuleMigration>>, LoaderError> {
        let manifest = module.manifest();
        let Some(installed) = self.installed.get(&manifest.name) else {
            return Ok(Vec::new());
        };
        let target = ModuleVersion::parse(&manifest.version)?;
        let mut due = Vec::new();
        for migration in module.migrations() {
            let version = ModuleVersion::parse(migration.version())?;
            if &version > installed && version <= target {
                due.push((version, migration));
            }
        }
        due.sort_by(|(left, _), (right, _)| left.cmp(right));
        Ok(due.into_iter().map(|(_, migration)| migration).collect())
    }
}
