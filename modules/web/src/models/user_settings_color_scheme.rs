use crisol_macros::extend;

use super::ColorScheme;

#[extend(model = "res.users.settings")]
pub struct UserSettingsColorScheme {
    #[field(
        string = "Color Scheme",
        selection,
        default = ColorScheme::System,
        required
    )]
    pub color_scheme: ColorScheme,
}
