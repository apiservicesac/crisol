use std::sync::Arc;

use crisol_orm::Registry;

pub struct AppliedModules {
    pub registry: Arc<Registry>,
    pub installed: Vec<String>,
    pub removed: Vec<String>,
}
