use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub(crate) struct ViewQuery {
    pub view: Option<String>,
}
