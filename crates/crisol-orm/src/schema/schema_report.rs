#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SchemaReport {
    pub tables_created: Vec<String>,
    pub columns_added: Vec<String>,
    pub columns_translated: Vec<String>,
    pub columns_made_optional: Vec<String>,
    pub foreign_keys_added: usize,
    pub indexes_ensured: usize,
    pub checks_added: usize,
    pub unindexed_orders: Vec<String>,
}

impl SchemaReport {
    pub fn is_unchanged(&self) -> bool {
        self.tables_created.is_empty()
            && self.columns_added.is_empty()
            && self.columns_translated.is_empty()
            && self.columns_made_optional.is_empty()
            && self.foreign_keys_added == 0
            && self.checks_added == 0
    }
}
