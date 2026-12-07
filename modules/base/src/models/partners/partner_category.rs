use crisol_core::typed::{Many2many, Many2one, One2many};
use crisol_macros::model;

use crate::models::Partner;

/// `res.partner.category`: tags of contacts, nested and colored.
#[model(
    name = "res.partner.category",
    description = "Partner Tags",
    order = "name, id",
    parent_store
)]
pub struct PartnerCategory {
    pub id: i64,
    #[field(string = "Name", help = "Name of the tag", required, translate)]
    pub name: String,
    #[field(string = "Color", help = "Color index of the tag", default = 0)]
    pub color: i64,
    #[field(
        string = "Category",
        help = "Tag this one belongs to",
        index,
        on_delete = "cascade"
    )]
    pub parent_id: Many2one<PartnerCategory>,
    #[field(
        string = "Child Tags",
        help = "Tags inside this one",
        inverse = "parent_id"
    )]
    pub child_ids: One2many<PartnerCategory>,
    #[field(
        help = "The active field allows you to hide the category without removing it.",
        default = true
    )]
    pub active: bool,
    #[field(
        string = "Partners",
        help = "Contacts with this tag",
        relation = "res_partner_res_partner_category_rel",
        column = "category_id",
        comodel_column = "partner_id"
    )]
    pub partner_ids: Many2many<Partner>,
}
