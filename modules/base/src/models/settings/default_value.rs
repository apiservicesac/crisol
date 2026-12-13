use crisol_core::typed::Many2one;
use crisol_loader::ReflectedField;
use crisol_macros::model;

use crate::models::{Company, User};

#[model(
    name = "ir.default",
    description = "Default Values",
    company = "company_id",
    owner = "user_id",
    rec_name = "field_id"
)]
pub struct DefaultValue {
    pub id: i64,
    #[field(string = "Field", required, index, on_delete = "cascade")]
    pub field_id: Many2one<ReflectedField>,
    #[field(
        string = "User",
        help = "If set, action binding only applies for this user.",
        index,
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
    #[field(
        string = "Company",
        help = "If set, action binding only applies for this company",
        index,
        on_delete = "cascade"
    )]
    pub company_id: Many2one<Company>,
    #[field(
        string = "Condition",
        help = "If set, applies the default upon condition."
    )]
    pub condition: Option<String>,
    #[field(string = "Default Value (JSON format)", required)]
    pub json_value: String,
}
