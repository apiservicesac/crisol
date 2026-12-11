use crisol_macros::model;

#[model(
    name = "res.users.apikeys.show",
    description = "Show API Key",
    transient
)]
pub struct ApiKeyShow {
    pub id: i64,
    #[field(string = "Key", help = "The new API key", readonly)]
    pub key: Option<String>,
}
