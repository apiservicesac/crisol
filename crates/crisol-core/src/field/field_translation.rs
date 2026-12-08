/// Whether and how a char, text or html field keeps one value per
/// language, stored as `jsonb` (`{"en_US": .., "es_PE": ..}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldTranslation {
    #[default]
    Untranslated,
    /// The whole value per language (Odoo's `translate=True`).
    Whole,
    /// Term by term (texts and labels of an XML value), like Odoo's
    /// `xml_translate`: every language keeps the same structure.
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
