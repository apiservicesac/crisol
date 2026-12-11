use crisol_core::Value;

use crate::sql::TranslatedText;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentContext {
    user_id: Option<i64>,
    company_ids: Vec<i64>,
    company_id: Option<i64>,
    timezone: Option<String>,
    language: String,
    session_id: Option<i64>,
    active_test: bool,
}

impl Default for EnvironmentContext {
    fn default() -> Self {
        Self {
            user_id: None,
            company_ids: Vec::new(),
            company_id: None,
            timezone: None,
            language: TranslatedText::SOURCE_LANGUAGE.to_owned(),
            session_id: None,
            active_test: true,
        }
    }
}

impl EnvironmentContext {
    pub fn with_user(mut self, user_id: i64) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn with_companies(mut self, company_ids: Vec<i64>) -> Self {
        self.company_ids = company_ids;
        self
    }

    pub fn with_company(mut self, company_id: i64) -> Self {
        self.company_id = Some(company_id);
        self
    }

    pub fn with_timezone(mut self, timezone: &str) -> Self {
        self.timezone = Some(timezone.to_owned());
        self
    }

    pub fn with_session(mut self, session_id: i64) -> Self {
        self.session_id = Some(session_id);
        self
    }

    pub fn with_language(mut self, language: &str) -> Self {
        self.language = language.to_owned();
        self
    }

    pub fn set_language(&mut self, language: &str) {
        self.language = language.to_owned();
    }

    pub fn set_active_test(&mut self, active_test: bool) {
        self.active_test = active_test;
    }

    pub fn user_id(&self) -> Option<i64> {
        self.user_id
    }

    pub(crate) fn user_value(&self) -> Value {
        self.user_id.map_or(Value::Null, Value::Integer)
    }

    pub fn company_ids(&self) -> &[i64] {
        &self.company_ids
    }

    pub fn company_id(&self) -> Option<i64> {
        self.company_id
            .or_else(|| self.company_ids.first().copied())
    }

    pub fn timezone(&self) -> Option<&str> {
        self.timezone.as_deref()
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn session_id(&self) -> Option<i64> {
        self.session_id
    }

    pub fn active_test(&self) -> bool {
        self.active_test
    }
}
