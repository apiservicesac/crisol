#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueryBudget {
    pub fixed: u64,
    pub per_record: u64,
}

impl QueryBudget {
    pub const fn constant(fixed: u64) -> Self {
        Self {
            fixed,
            per_record: 0,
        }
    }

    pub fn allowed(&self, records: u64) -> u64 {
        self.fixed + self.per_record * records
    }

    pub fn assert_within(&self, operation: &str, records: u64, executed: u64) {
        let allowed = self.allowed(records);
        assert!(
            executed <= allowed,
            "{operation} on {records} records ran {executed} statements, over its budget of \
             {allowed} ({} + {} per record)",
            self.fixed,
            self.per_record
        );
    }
}
