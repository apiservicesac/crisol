#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldTranslation {
    #[default]
    Untranslated,
    Whole,
    ByTerms,
}

impl FieldTranslation {
    pub fn is_translated(self) -> bool {
        self != Self::Untranslated
    }

    pub fn is_by_terms(self) -> bool {
        self == Self::ByTerms
    }
}
