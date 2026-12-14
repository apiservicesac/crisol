use crisol_core::typed::{Html, Image, Many2many, Many2one, One2many};
use crisol_macros::model;
use crisol_module_base::models::Company;
use crisol_module_mail::models::MailThread;
use crisol_module_uom::models::Uom;

use super::{Category, Product, Supplierinfo, Tag, TemplateAttributeLine};

#[model(
    name = "product.template",
    description = "Product",
    order = "is_favorite desc, name, id",
    company = "company_id",
    inherit = MailThread::NAME
)]
pub struct Template {
    pub id: i64,
    #[field(string = "Name", required, translate, index = "btree_trigram")]
    pub name: String,
    #[field(
        string = "Sequence",
        default = 1,
        help = "Gives the sequence order when displaying a product list"
    )]
    pub sequence: i64,
    #[field(string = "Description", translate)]
    pub description: Option<Html>,
    #[field(
        string = "Sales Description",
        translate,
        help = "A description of the Product that you want to communicate to your customers. This description will be copied to every Sales Order, Delivery Order and Customer Invoice/Credit Note"
    )]
    pub description_sale: Option<String>,
    #[field(string = "Purchase Description", translate)]
    pub description_purchase: Option<String>,
    #[field(
        string = "Product Type",
        selection = [("consu", "Goods"), ("service", "Service"), ("combo", "Combo")],
        default = "consu",
        required,
        help = "Goods are tangible materials and merchandise you provide.\nA service is a non-material product you provide."
    )]
    pub r#type: String,
    #[field(string = "Product Category", index, on_delete = "set_null")]
    pub categ_id: Option<Many2one<Category>>,
    #[field(string = "Sales Price", digits = (16, 2), default = 1.0, help = "Price at which the product is sold to customers.")]
    pub list_price: f64,
    #[field(string = "Cost", digits = (16, 2), help = "Value of the product (automatically computed in AVCO).\nUsed to value the product when the purchase cost is not known (e.g. inventory adjustment).\nUsed to compute margins on sale orders.")]
    pub standard_price: f64,
    #[field(string = "Volume", digits = (16, 4))]
    pub volume: f64,
    #[field(string = "Weight", digits = (16, 3))]
    pub weight: f64,
    #[field(string = "Sales", default = true)]
    pub sale_ok: bool,
    #[field(string = "Purchase", default = true)]
    pub purchase_ok: bool,
    #[field(
        string = "Unit",
        help = "Default unit of measure used for all stock operations.",
        on_delete = "restrict"
    )]
    pub uom_id: Option<Many2one<Uom>>,
    #[field(string = "Company", index, on_delete = "set_null")]
    pub company_id: Option<Many2one<Company>>,
    #[field(
        string = "Active",
        default = true,
        help = "If unchecked, it will allow you to hide the product without removing it."
    )]
    pub active: bool,
    #[field(string = "Color Index", default = 0)]
    pub color: i64,
    #[field(string = "Favorite")]
    pub is_favorite: bool,
    #[field(string = "Internal Reference", index)]
    pub default_code: Option<String>,
    #[field(
        string = "Barcode",
        copy = false,
        index,
        help = "International Article Number used for product identification."
    )]
    pub barcode: Option<String>,
    #[field(string = "Image", max_width = 1920, max_height = 1920)]
    pub image_1920: Option<Image>,
    #[field(
        string = "Tags",
        relation = "product_tag_product_template_rel",
        column = "product_template_id",
        comodel_column = "product_tag_id"
    )]
    pub product_tag_ids: Many2many<Tag>,
    #[field(string = "Product Attributes", inverse = "product_tmpl_id")]
    pub attribute_line_ids: One2many<TemplateAttributeLine>,
    #[field(string = "Products", inverse = "product_tmpl_id")]
    pub product_variant_ids: One2many<Product>,
    #[field(string = "Vendors", inverse = "product_tmpl_id")]
    pub seller_ids: One2many<Supplierinfo>,
}
