use crisol_macros::extend;

use super::ColorScheme;

#[extend(model = "res.users")]
pub struct UserColorScheme {
    #[field(
        string = "Color Scheme",
        selection,
        related = "res_users_settings_id.color_scheme"
    )]
    pub color_scheme: Option<ColorScheme>,
}
