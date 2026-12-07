/// How many statements an operation may run: a fixed part and a part per
/// record. Set-based operations have no part per record, so a budget
/// checked with many records fails as soon as a loop runs statements per
/// record (an N+1), whatever the exact count is today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueryBudget {
    pub fixed: u64,
    pub per_record: u64,
}

impl QueryBudget {
    /// A budget that does not grow with the records.
    pub const fn constant(fixed: u64) -> Self {
        Self {
            fixed,
            per_record: 0,
        }
    }

    /// The statements allowed for `records` records.
    pub fn allowed(&self, records: u64) -> u64 {
        self.fixed + self.per_record * records
    }

    /// Fails the test when `executed` statements for `records` records go
    /// over the budget.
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
