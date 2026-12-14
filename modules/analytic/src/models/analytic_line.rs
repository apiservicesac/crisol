use chrono::NaiveDate;
use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::{Company, Currency, Partner, User};
use crisol_module_uom::models::Uom;
use rust_decimal::Decimal;

use super::{AnalyticAccount, AnalyticPlan};

#[model(
    name = "account.analytic.line",
    description = "Analytic Line",
    order = "date desc, id desc",
    company = "company_id"
)]
pub struct AnalyticLine {
    pub id: i64,
    #[field(string = "Description", required)]
    pub name: String,
    #[field(string = "Date", required, index, default = today())]
    pub date: NaiveDate,
    #[field(
        string = "Amount",
        required,
        default = 0.0,
        currency_field = "currency_id"
    )]
    pub amount: Decimal,
    #[field(string = "Quantity", default = 0.0, digits = (16, 2))]
    pub unit_amount: f64,
    #[field(string = "Unit")]
    pub product_uom_id: Option<Many2one<Uom>>,
    #[field(string = "Analytic Account", required, index, on_delete = "restrict")]
    pub account_id: Many2one<AnalyticAccount>,
    #[field(string = "Plan", related = "account_id.root_plan_id", store)]
    pub plan_id: Option<Many2one<AnalyticPlan>>,
    #[field(string = "Partner")]
    pub partner_id: Option<Many2one<Partner>>,
    #[field(string = "User", index, default = user())]
    pub user_id: Option<Many2one<User>>,
    #[field(string = "Company", required, default = company())]
    pub company_id: Many2one<Company>,
    #[field(string = "Currency", related = "company_id.currency_id", store)]
    pub currency_id: Option<Many2one<Currency>>,
    #[field(
        string = "Category",
        selection = [("other", "Other")],
        default = "other"
    )]
    pub category: Option<String>,
}
