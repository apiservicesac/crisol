use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::ModelPermissions;

/// Compiled permissions shared by every request of a process, keyed by
/// subject and model. Entries belong to one permission generation: a
/// newer generation empties the cache, older ones are never stored.
#[derive(Debug, Default)]
pub struct PermissionCache {
    state: Mutex<(i64, HashMap<String, Arc<ModelPermissions>>)>,
}

impl PermissionCache {
    /// Above this many entries the cache starts over.
    pub const CAPACITY: usize = 20_000;

    pub fn get(&self, generation: i64, key: &str) -> Option<Arc<ModelPermissions>> {
        let state = self.state.lock().ok()?;
        if state.0 != generation {
            return None;
        }
        state.1.get(key).cloned()
    }

    pub fn store(&self, generation: i64, key: String, permissions: Arc<ModelPermissions>) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        if generation < state.0 {
            return;
        }
        if generation > state.0 || state.1.len() >= Self::CAPACITY {
            state.0 = generation;
            state.1.clear();
        }
        state.1.insert(key, permissions);
    }

    pub fn len(&self) -> usize {
        self.state
            .lock()
            .map(|state| state.1.len())
            .unwrap_or_default()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
