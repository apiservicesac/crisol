use crisol_macros::extend;

/// The user's theme on `res.users`, written from My Preferences onto
/// their settings (Odoo's `res.users.color_scheme`).
#[extend(model = "res.users")]
pub struct UserColorScheme {
    #[field(
        string = "Color Scheme",
        selection = [("system", "System"), ("light", "Light"), ("dark", "Dark")],
        related = "res_users_settings_id.color_scheme"
    )]
    pub color_scheme: Option<String>,
}
