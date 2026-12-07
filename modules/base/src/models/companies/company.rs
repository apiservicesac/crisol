use crisol_core::typed::{Binary, Html, Image, Many2many, Many2one, One2many};
use crisol_macros::model;

use crate::models::{Currency, PaperFormat, Partner, User, View};

/// `res.company`: a legal entity using the database. As in Odoo, a company
/// is a contact: its name, address, phone, email, website, tax ID and bank
/// accounts live on its partner (delegation to `res.partner`).
#[model(
    name = "res.company",
    description = "Companies",
    order = "sequence, name",
    parent_store,
    inherits = "res.partner:partner_id"
)]
pub struct Company {
    pub id: i64,
    #[field(
        string = "Active",
        help = "Archived companies are hidden",
        default = true
    )]
    pub active: bool,
    #[field(
        string = "Sequence",
        help = "Used to order Companies in the company switcher",
        default = 10
    )]
    pub sequence: i64,
    #[field(
        string = "Parent Company",
        help = "Company this branch belongs to",
        index,
        on_delete = "restrict"
    )]
    pub parent_id: Many2one<Company>,
    #[field(
        string = "Branches",
        help = "Branches of the company",
        inverse = "parent_id"
    )]
    pub child_ids: One2many<Company>,
    #[field(string = "Partner", help = "Contact holding the company's data", index)]
    pub partner_id: Many2one<Partner>,
    #[field(
        string = "Company Tagline",
        help = "Company tagline, which is included in a printed document's header or footer \
                (depending on the selected layout).",
        translate
    )]
    pub report_header: Option<Html>,
    #[field(
        string = "Report Footer",
        help = "Footer text displayed at the bottom of all reports.",
        translate
    )]
    pub report_footer: Option<Html>,
    #[field(
        string = "Company Details",
        help = "Header text displayed at the top of all reports.",
        translate
    )]
    pub company_details: Option<Html>,
    #[field(
        string = "Company Logo",
        help = "Logo of the company, scaled to 1920 pixels at most",
        max_width = 1920,
        max_height = 1920
    )]
    pub logo: Option<Image>,
    #[field(string = "Logo Web", related = "logo", store, max_width = 180)]
    pub logo_web: Option<Image>,
    #[field(string = "Currency", help = "Currency of the accounting")]
    pub currency_id: Many2one<Currency>,
    #[field(
        string = "Accepted Users",
        help = "Users who may work in the company",
        relation = "res_company_users_rel",
        column = "company_id",
        comodel_column = "user_id"
    )]
    pub user_ids: Many2many<User>,
    #[field(string = "Document Template", help = "Layout of the printed documents")]
    pub external_report_layout_id: Many2one<View>,
    #[field(
        string = "Paper format",
        help = "Paper the company's documents print on",
        on_delete = "set_null"
    )]
    pub paperformat_id: Many2one<PaperFormat>,
    #[field(
        string = "Font",
        help = "Font of the printed documents",
        selection = [
            ("Lato", "Lato"),
            ("Roboto", "Roboto"),
            ("Open_Sans", "Open Sans"),
            ("Montserrat", "Montserrat"),
            ("Oswald", "Oswald"),
            ("Raleway", "Raleway"),
            ("Tajawal", "Tajawal"),
            ("Fira_Mono", "Fira Mono")
        ],
        default = "Lato"
    )]
    pub font: Option<String>,
    #[field(string = "Primary Color", help = "Main color of the printed documents")]
    pub primary_color: Option<String>,
    #[field(
        string = "Secondary Color",
        help = "Second color of the printed documents"
    )]
    pub secondary_color: Option<String>,
    #[field(
        string = "Layout Background",
        help = "Background of the printed documents",
        selection = [("Blank", "Blank"), ("Demo logo", "Demo logo"), ("Custom", "Custom")],
        default = "Blank",
        required
    )]
    pub layout_background: String,
    #[field(
        string = "Background Image",
        help = "Custom background of the printed documents"
    )]
    pub layout_background_image: Option<Binary>,
}
