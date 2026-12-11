use crisol_macros::extend;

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
