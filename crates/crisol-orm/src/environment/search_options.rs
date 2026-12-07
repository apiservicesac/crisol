/// Order and paging of a search. Without an order, the model's default applies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchOptions {
    pub order: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    /// Also return archived records (`active = false`), Odoo's `active_test=False`.
    pub include_archived: bool,
    /// Counts stop at this many records (`search_count_with`).
    pub count_limit: Option<i64>,
}

impl SearchOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn order(mut self, order: &str) -> Self {
        self.order = Some(order.to_owned());
        self
    }

    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn offset(mut self, offset: i64) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn count_limit(mut self, count_limit: i64) -> Self {
        self.count_limit = Some(count_limit);
        self
    }

    pub fn include_archived(mut self) -> Self {
        self.include_archived = true;
        self
    }
}
