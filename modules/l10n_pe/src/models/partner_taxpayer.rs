use crisol_macros::{extend, methods};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::{PartnerEnrichment, TaxpayerLookup};

/// What SUNAT says of a Peruvian contact, and the Look up RUC/DNI button of
/// the contact form (instead of Odoo's paid partner autocomplete).
#[extend(model = "res.partner")]
pub struct PartnerTaxpayer {
    #[field(
        string = "SUNAT Status",
        help = "Taxpayer status in SUNAT's registry (ACTIVO, BAJA DEFINITIVA…), filled by the RUC lookup"
    )]
    pub l10n_pe_taxpayer_state: Option<String>,
    #[field(
        string = "Domicile Condition",
        help = "Condition of the fiscal address in SUNAT's registry (HABIDO, NO HABIDO…), filled by the RUC lookup"
    )]
    pub l10n_pe_domicile_condition: Option<String>,
    #[field(
        string = "RUC/DNI Lookup Enabled",
        compute = "compute_l10n_pe_lookup_enabled",
        depends = ["id"]
    )]
    pub l10n_pe_lookup_enabled: bool,
}

#[methods]
impl PartnerTaxpayer {
    /// `{"number"}` → `{"values"}` the form takes from the RUC or DNI.
    #[api(read)]
    async fn l10n_pe_lookup(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let number = arguments
            .get("number")
            .and_then(Json::as_str)
            .unwrap_or_default();
        PartnerEnrichment::values(environment, number).await
    }

    #[api(private)]
    async fn compute_l10n_pe_lookup_enabled(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let enabled = TaxpayerLookup::enabled(environment).await?;
        Ok(ComputeArguments::same_for_all(
            &arguments,
            Json::Bool(enabled),
        ))
    }
}
