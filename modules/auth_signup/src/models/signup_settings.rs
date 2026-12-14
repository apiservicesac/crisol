use crisol_macros::extend;
use crisol_module_base::models::ConfigSettings;

use crate::services::SignupPolicy;

#[extend(model = ConfigSettings::NAME)]
pub struct SignupSettings {
    #[field(
        string = "Enable password reset from Login page",
        config_parameter = SignupPolicy::RESET_PASSWORD_PARAMETER
    )]
    pub auth_signup_reset_password: bool,
    #[field(
        string = "Customer Account",
        selection = [("b2b", "On invitation"), ("b2c", "Free sign up")],
        config_parameter = SignupPolicy::INVITATION_SCOPE_PARAMETER
    )]
    pub auth_signup_uninvited: Option<String>,
}
