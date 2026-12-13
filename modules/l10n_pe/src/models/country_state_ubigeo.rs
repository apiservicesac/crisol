use crisol_macros::extend;
use crisol_module_base::models::CountryState;

#[extend(model = CountryState::NAME)]
pub struct CountryStateUbigeo {
    #[field(
        string = "Ubigeo",
        help = "INEI ubigeo code of the department, e.g. 15 for Lima",
        index
    )]
    pub l10n_pe_ubigeo: Option<String>,
}
