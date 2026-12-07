use crisol_macros::model;

/// `res.users.apikeys.show`: the dialog showing a new API key once. Its
/// record is never saved: the key comes in the action's context
/// (`default_key`) and leaves with the dialog.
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
