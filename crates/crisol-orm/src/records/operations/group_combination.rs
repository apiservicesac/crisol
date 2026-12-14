use std::collections::BTreeMap;

use crisol_core::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct GroupCombination {
    pub values: Vec<Value>,
    pub count: i64,
    pub sums: BTreeMap<String, Value>,
}
