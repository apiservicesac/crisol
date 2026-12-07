use crisol_core::{Domain, DomainOperator, FieldValues, ModuleManifest, Value};
use crisol_orm::{Environment, SearchOptions};
use serde_json::json;

use crate::{ExternalIdentifier, ExternalIdentifierStore, LoadedIdentifiers, LoaderError};

/// Writes an installed module into `ir.module.module` with the metadata of
/// its manifest, its dependencies (`ir.module.module.dependency`) and its
/// category (`ir.module.category`, created from the manifest's path such as
/// `Hidden/Core` with Odoo's identifiers `base.module_category_hidden` and
/// `base.module_category_hidden_core`), which count as loaded so updates keep them.
pub struct ModuleRecorder;

impl ModuleRecorder {
    pub const MODULE_MODEL: &'static str = "ir.module.module";
    pub const DEPENDENCY_MODEL: &'static str = "ir.module.module.dependency";
    pub const CATEGORY_MODEL: &'static str = "ir.module.category";
    pub const CATEGORY_MODULE: &'static str = "base";
    pub const CATEGORY_PREFIX: &'static str = "module_category_";
    /// The top category whose modules the Apps screen does not show.
    pub const HIDDEN_CATEGORY: &'static str = "Hidden";

    pub const INSTALLED: &'static str = "installed";
    pub const UNINSTALLED: &'static str = "uninstalled";
    pub const TO_INSTALL: &'static str = "to install";

    /// Writes an installed module.
    pub async fn record(
        environment: &mut Environment,
        manifest: &ModuleManifest,
        loaded: &mut LoadedIdentifiers,
    ) -> Result<(), LoaderError> {
        Self::write(environment, manifest, Self::INSTALLED, loaded).await
    }

    /// Writes a module that is available but not installed, as Odoo's
    /// `update_list`, so the Apps screen offers it; one marked `to install`
    /// keeps its mark.
    pub async fn record_available(
        environment: &mut Environment,
        manifest: &ModuleManifest,
        loaded: &mut LoadedIdentifiers,
    ) -> Result<(), LoaderError> {
        Self::write(environment, manifest, Self::UNINSTALLED, loaded).await
    }

    async fn write(
        environment: &mut Environment,
        manifest: &ModuleManifest,
        state: &str,
        loaded: &mut LoadedIdentifiers,
    ) -> Result<(), LoaderError> {
        let category = Self::category(environment, &manifest.category, loaded).await?;
        let shortdesc = if manifest.shortdesc.is_empty() {
            &manifest.name
        } else {
            &manifest.shortdesc
        };
        let values = FieldValues::new()
            .with("name", manifest.name.as_str())
            .with("shortdesc", shortdesc.as_str())
            .with("latest_version", manifest.version.as_str())
            .with("summary", Self::text(&manifest.summary))
            .with("description", Self::text(&manifest.description))
            .with("author", Self::text(&manifest.author))
            .with("website", Self::text(&manifest.website))
            .with("license", manifest.license.as_str())
            .with("application", manifest.application)
            .with("auto_install", manifest.auto_install)
            .with("icon", Self::text(&manifest.icon))
            .with("category_id", category.map_or(Value::Null, Value::Integer))
            .with("state", state);
        let module_id = Self::upsert(environment, &manifest.name, values).await?;
        Self::dependencies(environment, module_id, &manifest.depends).await
    }

    async fn upsert(
        environment: &mut Environment,
        name: &str,
        values: FieldValues,
    ) -> Result<i64, LoaderError> {
        let domain = Domain::condition("name", DomainOperator::Equal, json!(name));
        let existing = environment
            .search(Self::MODULE_MODEL, &domain, &SearchOptions::new())
            .await?;
        if let Some(id) = existing.ids().first().copied() {
            let current = existing.read(environment, &["state"]).await?;
            let marked = current
                .first()
                .and_then(|row| row.get("state"))
                .and_then(Value::as_text)
                == Some(Self::TO_INSTALL);
            let mut values = values;
            if marked && values.get("state").and_then(Value::as_text) == Some(Self::UNINSTALLED) {
                values.remove("state");
            }
            existing.write(environment, values).await?;
            return Ok(id);
        }
        let created = environment.create(Self::MODULE_MODEL, vec![values]).await?;
        Ok(created.ids()[0])
    }

    /// Replaces the dependencies of the module, linking those already known.
    async fn dependencies(
        environment: &mut Environment,
        module_id: i64,
        depends: &[String],
    ) -> Result<(), LoaderError> {
        let domain = Domain::condition("module_id", DomainOperator::Equal, json!(module_id));
        environment
            .search(Self::DEPENDENCY_MODEL, &domain, &SearchOptions::new())
            .await?
            .unlink(environment)
            .await?;
        if depends.is_empty() {
            return Ok(());
        }
        let known = environment
            .search_read(
                Self::MODULE_MODEL,
                &Domain::condition("name", DomainOperator::In, json!(depends)),
                &["name"],
                &SearchOptions::new(),
            )
            .await?;
        let rows = depends
            .iter()
            .map(|name| {
                let depend_id = known
                    .iter()
                    .find(|module| module.get("name").and_then(Value::as_text) == Some(name))
                    .and_then(|module| module.get("id").cloned())
                    .unwrap_or(Value::Null);
                FieldValues::new()
                    .with("module_id", module_id)
                    .with("name", name.as_str())
                    .with("depend_id", depend_id)
            })
            .collect();
        environment.create(Self::DEPENDENCY_MODEL, rows).await?;
        Ok(())
    }

    /// The category of a path, created with its parents when missing.
    async fn category(
        environment: &mut Environment,
        path: &str,
        loaded: &mut LoadedIdentifiers,
    ) -> Result<Option<i64>, LoaderError> {
        let mut parent: Option<i64> = None;
        let mut slug = String::new();
        for (depth, name) in path
            .split('/')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .enumerate()
        {
            if depth > 0 {
                slug.push('_');
            }
            slug.push_str(&Self::slug(name));
            let identifier = ExternalIdentifier {
                module: Self::CATEGORY_MODULE.to_owned(),
                name: format!("{}{slug}", Self::CATEGORY_PREFIX),
            };
            let id = match ExternalIdentifierStore::lookup(environment, &identifier).await? {
                Some((_, id, _)) => id,
                None => {
                    let values = FieldValues::new()
                        .with("name", name)
                        .with("parent_id", parent.map_or(Value::Null, Value::Integer))
                        .with("visible", !(depth == 0 && name == Self::HIDDEN_CATEGORY));
                    let created = environment
                        .create(Self::CATEGORY_MODEL, vec![values])
                        .await?;
                    let id = created.ids()[0];
                    ExternalIdentifierStore::register(
                        environment,
                        &identifier,
                        Self::CATEGORY_MODEL,
                        id,
                        false,
                    )
                    .await?;
                    id
                }
            };
            loaded.insert(identifier);
            parent = Some(id);
        }
        Ok(parent)
    }

    /// `Accounting/Localizations` → `accounting`, `localizations`, as Odoo
    /// names category identifiers.
    fn slug(name: &str) -> String {
        name.chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() {
                    character.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect()
    }

    fn text(text: &str) -> Value {
        if text.is_empty() {
            Value::Null
        } else {
            Value::from(text)
        }
    }
}
