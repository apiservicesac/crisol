use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::{Company, ReflectedField, User};

/// `ir.default`: user-defined default values for fields, for everyone or
/// for one user or company. `DefaultValues` sets and reads them; the ORM
/// applies them when records are created.
#[model(
    name = "ir.default",
    description = "Default Values",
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
