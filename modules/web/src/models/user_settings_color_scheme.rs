use crisol_macros::extend;
use crisol_module_base::models::UserSettings;

use super::ColorScheme;

#[extend(model = UserSettings::NAME)]
pub struct UserSettingsColorScheme {
    #[field(
        string = "Color Scheme",
        selection,
        default = ColorScheme::System,
        required
    )]
    pub color_scheme: ColorScheme,
}
