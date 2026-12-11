use crisol_macros::extend;

#[extend(model = "res.country.state")]
pub struct CountryStateUbigeo {
    #[field(
        string = "Ubigeo",
        help = "INEI ubigeo code of the department, e.g. 15 for Lima",
        index
    )]
    pub l10n_pe_ubigeo: Option<String>,
}
