use crisol_macros::extend;

/// The theme of the web client a user picks (Odoo's
/// `res.users.settings.color_scheme`): the system's, light or dark.
#[extend(model = "res.users.settings")]
pub struct UserSettingsColorScheme {
    #[field(
        string = "Color Scheme",
        selection = [("system", "System"), ("light", "Light"), ("dark", "Dark")],
        default = "system",
        required
    )]
    pub color_scheme: String,
}
