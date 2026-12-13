use crisol_macros::extend;
use crisol_module_base::models::ConfigSettings;

use crate::services::TaxpayerLookup;

#[extend(model = ConfigSettings::NAME)]
pub struct LookupSettings {
    #[field(
        string = "RUC/DNI Lookup Service",
        help = "Address of the SUNAT/RENIEC query service, e.g. https://api-sunat.example.com. Leave it empty to turn the lookup off.",
        config_parameter = TaxpayerLookup::URL_PARAMETER
    )]
    pub l10n_pe_lookup_url: Option<String>,
    #[field(
        string = "API Key",
        help = "Key the service expects in its X-API-Key header.",
        config_parameter = TaxpayerLookup::API_KEY_PARAMETER,
        secret
    )]
    pub l10n_pe_lookup_api_key: Option<String>,
}
