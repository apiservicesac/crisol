use crisol_core::GroupExpression;
use serde::Serialize;

/// Who is calling: the user, their companies and their groups (implied included).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UserContext {
    pub user_id: i64,
    pub name: String,
    pub login: String,
    #[serde(rename = "lang")]
    pub language: String,
    /// The user's IANA timezone (`America/Lima`), when they chose one.
    #[serde(rename = "tz")]
    pub timezone: Option<String>,
    /// The `auth.session` the user logged in with; none for API keys.
    pub session_id: Option<i64>,
    pub company_id: i64,
    pub company_ids: Vec<i64>,
    pub group_ids: Vec<i64>,
    /// External identifiers of the groups, e.g. `base.group_system`.
    pub group_xml_ids: Vec<String>,
}

impl UserContext {
    /// The current company and the allowed ones: the default company joins
    /// a user without companies, and a default company the user may not
    /// see gives way to the first allowed one.
    pub(crate) fn settled_companies(company_id: i64, mut company_ids: Vec<i64>) -> (i64, Vec<i64>) {
        match company_ids.first() {
            None => {
                company_ids.push(company_id);
                (company_id, company_ids)
            }
            Some(first) if !company_ids.contains(&company_id) => (*first, company_ids),
            Some(_) => (company_id, company_ids),
        }
    }

    pub fn has_group(&self, xml_id: &str) -> bool {
        self.group_xml_ids.iter().any(|group| group == xml_id)
    }

    /// Whether the user passes a `groups="a,b,!c"` expression.
    pub fn matches_groups(&self, expression: &str) -> bool {
        GroupExpression::parse(expression).matches(|group| self.has_group(group))
    }
}
