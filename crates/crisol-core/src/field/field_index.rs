#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldIndex {
    None,
    Btree,
    Trigram,
    BtreeAndTrigram,
    Prefix,
}

impl FieldIndex {
    pub fn has_btree(self) -> bool {
        matches!(self, Self::Btree | Self::BtreeAndTrigram)
    }

    pub fn has_trigram(self) -> bool {
        matches!(self, Self::Trigram | Self::BtreeAndTrigram)
    }
}
