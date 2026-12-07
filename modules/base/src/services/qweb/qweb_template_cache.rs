use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use crisol_qweb::CompiledTemplate;

/// Compiled QWeb templates shared by every request of the process, by
/// database, view and language. Each entry keeps the stamp of the views it
/// was compiled from (`QwebTemplateStore::stamp`): any change to the views
/// of the database, in any process, makes it stale.
pub struct QwebTemplateCache;

impl QwebTemplateCache {
    /// Beyond this many templates the cache starts over.
    pub const CAPACITY: usize = 4096;

    pub fn get(key: &(String, i64, String), stamp: &str) -> Option<Arc<CompiledTemplate>> {
        let entries = Self::entries()
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        entries
            .get(key)
            .filter(|(entry_stamp, _)| entry_stamp == stamp)
            .map(|(_, template)| template.clone())
    }

    pub fn put(key: (String, i64, String), stamp: String, template: Arc<CompiledTemplate>) {
        let mut entries = Self::entries()
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if entries.len() >= Self::CAPACITY {
            entries.clear();
        }
        entries.insert(key, (stamp, template));
    }

    #[allow(clippy::type_complexity)]
    fn entries() -> &'static Mutex<HashMap<(String, i64, String), (String, Arc<CompiledTemplate>)>>
    {
        static ENTRIES: OnceLock<
            Mutex<HashMap<(String, i64, String), (String, Arc<CompiledTemplate>)>>,
        > = OnceLock::new();
        ENTRIES.get_or_init(|| Mutex::new(HashMap::new()))
    }
}
