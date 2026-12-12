use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use crate::{ModelPermissions, PermissionCacheKey};

#[derive(Debug, Default)]
pub struct PermissionCache {
    state: Mutex<(i64, HashMap<PermissionCacheKey, Arc<ModelPermissions>>)>,
}

impl PermissionCache {
    pub const CAPACITY: usize = 20_000;

    pub fn get(&self, generation: i64, key: &PermissionCacheKey) -> Option<Arc<ModelPermissions>> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.0 != generation {
            return None;
        }
        state.1.get(key).cloned()
    }

    pub fn store(
        &self,
        generation: i64,
        key: PermissionCacheKey,
        permissions: Arc<ModelPermissions>,
    ) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        // A late store from an older generation must not overwrite newer permissions.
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
            .unwrap_or_else(PoisonError::into_inner)
            .1
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
