use std::collections::{BTreeMap, BTreeSet};

use crisol_views::DataValue;

/// A data record as all the data files leave it: the values of its
/// translatable fields and the modules whose data files write it.
#[derive(Debug, Clone, Default)]
pub(crate) struct ExportedRecord {
    pub model: String,
    pub values: BTreeMap<String, DataValue>,
    pub modules: BTreeSet<String>,
}
