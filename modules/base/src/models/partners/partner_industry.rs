use crisol_macros::model;

/// `res.partner.industry`: the sector a contact works in.
#[model(
    name = "res.partner.industry",
    description = "Industry",
    order = "name, id"
)]
pub struct PartnerIndustry {
    pub id: i64,
    #[field(string = "Name", help = "Short name of the industry", translate)]
    pub name: Option<String>,
    #[field(
        string = "Full Name",
        help = "Name of the industry in the classification",
        translate
    )]
    pub full_name: Option<String>,
    #[field(
        string = "Active",
        help = "Archived industries are hidden",
        default = true
    )]
    pub active: bool,
}
