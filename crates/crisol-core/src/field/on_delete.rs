/// What happens to a many2one column when the referenced record is deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnDelete {
    SetNull,
    Restrict,
    Cascade,
}

impl OnDelete {
    pub fn sql(self) -> &'static str {
        match self {
            Self::SetNull => "SET NULL",
            Self::Restrict => "RESTRICT",
            Self::Cascade => "CASCADE",
        }
    }
}
