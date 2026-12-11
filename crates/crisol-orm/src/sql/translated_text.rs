use crisol_core::{LanguageChain, Value};
use serde_json::{Map, Value as Json};

use super::SqlParameters;

pub struct TranslatedText;

impl TranslatedText {
    pub const SOURCE_LANGUAGE: &'static str = LanguageChain::SOURCE_LANGUAGE;

    pub fn fallback_chain(language: &str) -> Vec<String> {
        LanguageChain::of(language).lookup_order()
    }

    pub fn pick(stored: Option<Json>, language: &str) -> Value {
        let Some(Json::Object(translations)) = stored else {
            return Value::Null;
        };
        Self::fallback_chain(language)
            .iter()
            .find_map(|code| translations.get(code).and_then(Json::as_str))
            .or_else(|| translations.values().find_map(Json::as_str))
            .map_or(Value::Null, |text| Value::Text(text.to_owned()))
    }

    pub fn initial(value: &Value, language: &str) -> Value {
        match value {
            Value::Text(text) => {
                let mut translations = Map::new();
                translations.insert(Self::SOURCE_LANGUAGE.to_owned(), Json::from(text.as_str()));
                translations.insert(language.to_owned(), Json::from(text.as_str()));
                Value::Json(Json::Object(translations))
            }
            other => other.clone(),
        }
    }

    pub fn expression(column: &str, language: &str, parameters: &mut SqlParameters) -> String {
        let lookups: Vec<String> = Self::fallback_chain(language)
            .iter()
            .map(|code| format!("{column}->>{}", parameters.push_text(code)))
            .collect();
        format!("COALESCE({})", lookups.join(", "))
    }

    pub(crate) fn source_assignment(
        column: &str,
        value: &Value,
        parameters: &mut SqlParameters,
    ) -> String {
        let Value::Text(text) = value else {
            return format!("{column} = NULL");
        };
        let text = parameters.push_text(text);
        let source = parameters.push_text(Self::SOURCE_LANGUAGE);
        format!("{column} = jsonb_build_object({source}::text, {text}::text)")
    }

    pub fn assignment(
        column: &str,
        value: &Value,
        language: &str,
        parameters: &mut SqlParameters,
    ) -> String {
        let Value::Text(text) = value else {
            return format!("{column} = NULL");
        };
        let text = parameters.push_text(text);
        let language = parameters.push_text(language);
        let source = parameters.push_text(Self::SOURCE_LANGUAGE);
        format!(
            "{column} = CASE WHEN {column} IS NULL \
             THEN jsonb_build_object({source}::text, {text}::text, {language}::text, {text}::text) \
             ELSE {column} || jsonb_build_object({language}::text, {text}::text) END"
        )
    }
}
