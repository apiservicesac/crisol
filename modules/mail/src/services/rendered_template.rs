#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderedTemplate {
    pub model: String,
    pub body: Option<String>,
    pub fields: Vec<(&'static str, String)>,
    pub partner_ids: Vec<i64>,
    pub auto_delete: bool,
    pub mail_server_id: Option<i64>,
    pub attachment_ids: Vec<i64>,
    pub report_ids: Vec<i64>,
}

impl RenderedTemplate {
    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(field, _)| *field == name)
            .map(|(_, text)| text.as_str())
    }
}
