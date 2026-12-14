use crisol_core::typed::Many2one;
use crisol_macros::extend;
use crisol_module_base::models::ConfigSettings;

use super::Digest;
use crate::services::DigestSettingsParameters;

#[extend(model = ConfigSettings::NAME)]
pub struct DigestSettings {
    #[field(string = "Digest Emails", config_parameter = DigestSettingsParameters::ENABLED)]
    pub digest_emails: bool,
    #[field(string = "Digest Email", config_parameter = DigestSettingsParameters::DEFAULT_DIGEST)]
    pub digest_id: Option<Many2one<Digest>>,
}
