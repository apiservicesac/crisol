/// How a column is indexed. `Trigram` (GIN with pg_trgm) makes `ilike '%text%'`
/// searches fast, like Odoo's `index='trigram'`; `Prefix` serves `LIKE 'prefix%'`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldIndex {
    None,
    Btree,
    Trigram,
    /// Both: a btree for ordering and equality, and a trigram index for
    /// `ilike` (a model's `order` column that is also searched by text).
    BtreeAndTrigram,
    /// Btree with `text_pattern_ops`, for prefix searches (`LIKE 'abc%'`).
    Prefix,
}

impl FieldIndex {
    /// Whether the column gets a plain btree index, which also serves
    /// ordering.
    pub fn has_btree(self) -> bool {
        matches!(self, Self::Btree | Self::BtreeAndTrigram)
    }

    pub fn has_trigram(self) -> bool {
        matches!(self, Self::Trigram | Self::BtreeAndTrigram)
    }
}
