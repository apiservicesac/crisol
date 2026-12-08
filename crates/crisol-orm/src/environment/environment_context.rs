use crate::sql::TranslatedText;

/// Who an environment works for and how (Odoo's `env.uid` and
/// `env.context`): the user, the companies they may see and the current
/// one, the language of translatable fields, the timezone of dates, the
/// interactive session and `active_test`.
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

    /// The company the user works in now; without one, the first allowed company.
    pub fn with_company(mut self, company_id: i64) -> Self {
        self.company_id = Some(company_id);
        self
    }

    /// The user's IANA timezone (`America/Lima`, `Europe/Madrid`); dates such
    /// as `default_today` follow it. Without one, UTC applies.
    pub fn with_timezone(mut self, timezone: &str) -> Self {
        self.timezone = Some(timezone.to_owned());
        self
    }

    /// The interactive session (`auth.session` id) the request runs in, as
    /// Odoo's `request.session`; requests with an API key have none.
    pub fn with_session(mut self, session_id: i64) -> Self {
        self.session_id = Some(session_id);
        self
    }

    /// The language of translatable fields (`es_PE`); `en_US` by default.
    pub fn with_language(mut self, language: &str) -> Self {
        self.language = language.to_owned();
        self
    }

    /// Switches the language for the following operations (data loading).
    pub fn set_language(&mut self, language: &str) {
        self.language = language.to_owned();
    }

    /// Odoo's `active_test` context key: while true (the default), searches
    /// whose domain does not mention `active` leave archived records out;
    /// false (an action's `{'active_test': False}`) shows them as well.
    pub fn set_active_test(&mut self, active_test: bool) {
        self.active_test = active_test;
    }

    pub fn user_id(&self) -> Option<i64> {
        self.user_id
    }

    pub fn company_ids(&self) -> &[i64] {
        &self.company_ids
    }

    /// The current company (`default_company`), see `with_company`.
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
