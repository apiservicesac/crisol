use crisol_macros::extend;
use crisol_module_base::models::User;

use super::ColorScheme;

#[extend(model = User::NAME)]
pub struct UserColorScheme {
    #[field(
        string = "Color Scheme",
        selection,
        related = "res_users_settings_id.color_scheme"
    )]
    pub color_scheme: Option<ColorScheme>,
}
