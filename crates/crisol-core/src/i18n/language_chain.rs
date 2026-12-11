#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageChain {
    languages: Vec<String>,
}

impl LanguageChain {
    pub const SOURCE_LANGUAGE: &'static str = "en_US";
    pub(crate) const LATIN_AMERICAN_SPANISH: &'static str = "es_419";
    pub(crate) const SPAIN_SPANISH: &'static str = "es_ES";
    pub const SPANISH: &'static str = "es";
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

    pub fn file_order(&self) -> &[String] {
        &self.languages
    }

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
