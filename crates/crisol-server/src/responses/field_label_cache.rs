use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

use crisol_loader::{LanguageInstaller, ModelReflector};
use crisol_orm::{Environment, ModelSchema, Registry};

use super::FieldLabels;
use crate::ApiError;

/// The field labels of each model and language, read once per registry:
/// they only change when modules are installed (a new registry), when a
/// language's terms are loaded or when the reflected fields are edited
/// (both clear it). Labels are read as the superuser: they are the
/// interface's text, not data.
#[derive(Debug, Default)]
pub struct FieldLabelCache {
    /// The registry the labels belong to; locked first, with `labels`.
    registry: Mutex<Weak<Registry>>,
    /// Labels by `model|language`.
    labels: Mutex<HashMap<String, Arc<FieldLabels>>>,
}

impl FieldLabelCache {
    /// Models whose changes alter labels.
    /// Labels come from fields and selections, translated in the active
    /// languages: a write on any of them clears the cache.
    pub(crate) const SOURCE_MODELS: [&'static str; 3] = [
        ModelReflector::FIELD_MODEL,
        ModelReflector::SELECTION_MODEL,
        LanguageInstaller::LANGUAGE_MODEL,
    ];

    pub async fn labels(
        &self,
        environment: &mut Environment,
        schema: &ModelSchema,
    ) -> Result<Arc<FieldLabels>, ApiError> {
        let key = format!("{}|{}", schema.name, environment.context().language());
        if let Some(found) = self.cached(environment.registry(), &key) {
            return Ok(found);
        }
        let loaded = environment
            .as_superuser(async |environment| FieldLabels::load(environment, schema).await)
            .await;
        let labels = Arc::new(loaded?);
        self.store(environment.registry(), key, labels.clone());
        Ok(labels)
    }

    /// Forgets every label, after terms were loaded or fields edited.
    pub fn clear(&self) {
        if let Ok(mut labels) = self.labels.lock() {
            labels.clear();
        }
    }

    fn cached(&self, registry: &Arc<Registry>, key: &str) -> Option<Arc<FieldLabels>> {
        let current = self.registry.lock().ok()?;
        if !Weak::ptr_eq(&current, &Arc::downgrade(registry)) {
            return None;
        }
        self.labels.lock().ok()?.get(key).cloned()
    }

    fn store(&self, registry: &Arc<Registry>, key: String, labels: Arc<FieldLabels>) {
        let Ok(mut current) = self.registry.lock() else {
            return;
        };
        let Ok(mut known) = self.labels.lock() else {
            return;
        };
        if !Weak::ptr_eq(&current, &Arc::downgrade(registry)) {
            *current = Arc::downgrade(registry);
            known.clear();
        }
        known.insert(key, labels);
    }
}
