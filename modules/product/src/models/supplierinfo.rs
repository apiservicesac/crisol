use chrono::NaiveDate;
use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::{Company, Currency, Partner};

use super::{Product, Template};

#[model(
    name = "product.supplierinfo",
    description = "Supplier Pricelist",
    order = "sequence, min_qty desc, price, id"
)]
pub struct Supplierinfo {
    pub id: i64,
    #[field(
        string = "Vendor",
        required,
        index,
        on_delete = "cascade",
        help = "Vendor of this product"
    )]
    pub partner_id: Many2one<Partner>,
    #[field(
        string = "Vendor Product Name",
        help = "This vendor's product name will be used when printing a request for quotation. Keep empty to use the internal one."
    )]
    pub product_name: Option<String>,
    #[field(
        string = "Vendor Product Code",
        help = "This vendor's product code will be used when printing a request for quotation. Keep empty to use the internal one."
    )]
    pub product_code: Option<String>,
    #[field(
        string = "Sequence",
        default = 1,
        help = "Assigns the priority to the list of product vendor."
    )]
    pub sequence: i64,
    #[field(string = "Quantity", digits = (16, 2), default = 0.0, required, help = "The quantity to purchase from this vendor to benefit from the price, expressed in the vendor Product Unit if not any, in the default unit of measure of the product otherwise.")]
    pub min_qty: f64,
    #[field(string = "Unit Price", digits = (16, 2), default = 0.0, required, help = "The price to purchase a product")]
    pub price: f64,
    #[field(string = "Company", default = company(), index, on_delete = "cascade")]
    pub company_id: Option<Many2one<Company>>,
    #[field(string = "Currency", required, on_delete = "restrict")]
    pub currency_id: Many2one<Currency>,
    #[field(string = "Start Date", help = "Start date for this vendor price")]
    pub date_start: Option<NaiveDate>,
    #[field(string = "End Date", help = "End date for this vendor price")]
    pub date_end: Option<NaiveDate>,
    #[field(
        string = "Product Variant",
        index,
        on_delete = "cascade",
        help = "If not set, the vendor price will apply to all variants of this product."
    )]
    pub product_id: Option<Many2one<Product>>,
    #[field(string = "Product Template", index, on_delete = "cascade")]
    pub product_tmpl_id: Option<Many2one<Template>>,
    #[field(
        string = "Delivery Lead Time",
        default = 1,
        required,
        help = "Delivery lead time, in days. It's the number of days, promised by the vendor, between the confirmation of the purchase order and the receipt of the products in your warehouse. Used by the scheduler for automatic computation of the purchase order planning."
    )]
    pub delay: i64,
}
