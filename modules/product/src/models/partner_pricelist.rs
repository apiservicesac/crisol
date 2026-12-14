use crisol_core::typed::Many2one;
use crisol_macros::extend;
use crisol_module_base::models::Partner;

use super::Pricelist;

#[extend(model = Partner::NAME)]
pub struct PartnerPricelist {
    #[field(
        string = "Pricelist",
        help = "This pricelist will be used, instead of the default one, for sales to the current partner",
        on_delete = "set_null"
    )]
    pub property_product_pricelist: Option<Many2one<Pricelist>>,
}
