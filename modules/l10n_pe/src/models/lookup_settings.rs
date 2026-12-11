use crisol_macros::extend;

#[extend(model = "res.config.settings")]
pub struct LookupSettings {
    #[field(
        string = "RUC/DNI Lookup Service",
        help = "Address of the SUNAT/RENIEC query service, e.g. https://api-sunat.example.com. Leave it empty to turn the lookup off.",
        config_parameter = "l10n_pe.lookup_url"
    )]
    pub l10n_pe_lookup_url: Option<String>,
    #[field(
        string = "API Key",
        help = "Key the service expects in its X-API-Key header.",
        config_parameter = "l10n_pe.lookup_api_key",
        secret
    )]
    pub l10n_pe_lookup_api_key: Option<String>,
}
