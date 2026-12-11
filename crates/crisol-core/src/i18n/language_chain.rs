/// The languages a language falls back to, as Odoo reads its translation
/// files: the base language, then the regional bases, then the language
/// itself (`es_PE` → `es`, `es_419`, `es_PE`). Translation files load in
/// that order, each overriding the previous; stored translatable values are
/// read the other way round, ending in the source language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageChain {
    /// From the most general language to the language itself.
    languages: Vec<String>,
}

impl LanguageChain {
    /// The language every translatable value has: the source of translations.
    pub const SOURCE_LANGUAGE: &'static str = "en_US";
    /// Spanish of Latin America: the second base of every Spanish but Spain's.
    pub(crate) const LATIN_AMERICAN_SPANISH: &'static str = "es_419";
    pub(crate) const SPAIN_SPANISH: &'static str = "es_ES";
    pub const SPANISH: &'static str = "es";
    /// Chinese of Hong Kong reads Taiwan's Chinese before its own.
    pub(crate) const HONG_KONG_CHINESE: &'static str = "zh_HK";
    pub(crate) const TAIWAN_CHINESE: &'static str = "zh_TW";

    pub fn of(language: &str) -> Self {
        let base = language.split('_').next().unwrap_or(language);
        let mut languages = vec![base.to_owned()];
        if base == Self::SPANISH
            && language != Self::SPAIN_SPANISH
            && language != Self::LATIN_AMERICAN_SPANISH
        {
            languages.push(Self::LATIN_AMERICAN_SPANISH.to_owned());
        }
        if language == Self::HONG_KONG_CHINESE {
            languages.push(Self::TAIWAN_CHINESE.to_owned());
        }
        if language != base {
            languages.push(language.to_owned());
        }
        Self { languages }
    }

    /// The order translation files load in: `es_PE` → `[es, es_419, es_PE]`.
    pub fn file_order(&self) -> &[String] {
        &self.languages
    }

    /// The order stored values are looked up in: `es_PE` →
    /// `[es_PE, es_419, es, en_US]`.
    pub fn lookup_order(&self) -> Vec<String> {
        let mut order: Vec<String> = self.languages.iter().rev().cloned().collect();
        if !order
            .iter()
            .any(|language| language == Self::SOURCE_LANGUAGE)
        {
            order.push(Self::SOURCE_LANGUAGE.to_owned());
        }
        order
    }
}
