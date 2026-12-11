use std::collections::{BTreeMap, BTreeSet};

use crisol_views::DataValue;

#[derive(Debug, Clone, Default)]
pub(crate) struct ExportedRecord {
    pub model: String,
    pub values: BTreeMap<String, DataValue>,
    pub modules: BTreeSet<String>,
}
