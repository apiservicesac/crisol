use serde::Deserialize;

/// Query string of the view endpoint.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct ViewQuery {
    /// External identifier of the view an action names (`base.view_users_form_simple_modif`)
    /// instead of the model's primary view of the type.
    pub view: Option<String>,
}
