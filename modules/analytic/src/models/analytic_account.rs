use crisol_core::typed::{Many2one, One2many};
use crisol_macros::{methods, model};
use crisol_module_base::models::{Company, Currency, Partner};
use crisol_module_mail::models::MailThread;
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use rust_decimal::Decimal;
use serde_json::{Value as Json, json};

use super::{AnalyticLine, AnalyticPlan};
use crate::services::{AccountBalances, AccountTotals};

#[model(
    name = "account.analytic.account",
    description = "Analytic Account",
    inherit = MailThread::NAME,
    order = "plan_id, name asc",
    company = "company_id"
)]
pub struct AnalyticAccount {
    pub id: i64,
    #[field(string = "Analytic Account", required, translate, index, tracking)]
    pub name: String,
    #[field(string = "Reference", index, tracking)]
    pub code: Option<String>,
    #[field(
        string = "Active",
        default = true,
        tracking,
        help = "Deactivate the account to hide it without removing it."
    )]
    pub active: bool,
    #[field(string = "Plan", required, index)]
    pub plan_id: Many2one<AnalyticPlan>,
    #[field(string = "Root Plan", related = "plan_id.root_id", store)]
    pub root_plan_id: Option<Many2one<AnalyticPlan>>,
    #[field(string = "Color Index", related = "plan_id.color")]
    pub color: i64,
    #[field(string = "Analytic Lines", inverse = "account_id")]
    pub line_ids: One2many<AnalyticLine>,
    #[field(string = "Company", default = company())]
    pub company_id: Option<Many2one<Company>>,
    #[field(string = "Customer", tracking, index, on_delete = "restrict")]
    pub partner_id: Option<Many2one<Partner>>,
    #[field(string = "Currency", related = "company_id.currency_id")]
    pub currency_id: Option<Many2one<Currency>>,
    #[field(
        string = "Balance",
        compute = "compute_balance",
        depends = ["line_ids"],
        currency_field = "currency_id"
    )]
    pub balance: Decimal,
    #[field(
        string = "Debit",
        compute = "compute_debit",
        depends = ["line_ids"],
        currency_field = "currency_id"
    )]
    pub debit: Decimal,
    #[field(
        string = "Credit",
        compute = "compute_credit",
        depends = ["line_ids"],
        currency_field = "currency_id"
    )]
    pub credit: Decimal,
}

#[methods]
impl AnalyticAccount {
    #[api(private)]
    async fn compute_balance(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        Self::totals(environment, &arguments, |totals| totals.balance()).await
    }

    #[api(private)]
    async fn compute_debit(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        Self::totals(environment, &arguments, |totals| totals.debit).await
    }

    #[api(private)]
    async fn compute_credit(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        Self::totals(environment, &arguments, |totals| totals.credit).await
    }
}

impl AnalyticAccount {
    async fn totals(
        environment: &mut Environment,
        arguments: &Json,
        pick: impl Fn(AccountTotals) -> Decimal,
    ) -> Result<Json, OrmError> {
        let ids: Vec<Option<i64>> = ComputeArguments::records(arguments)
            .iter()
            .map(|row| row.get("id").and_then(Json::as_i64))
            .collect();
        let known: Vec<i64> = ids.iter().flatten().copied().collect();
        let balances = AccountBalances::of(environment, &known).await?;
        Ok(Json::Array(
            ids.iter()
                .map(|id| {
                    let totals = id
                        .and_then(|id| balances.get(&id).copied())
                        .unwrap_or_default();
                    json!(pick(totals))
                })
                .collect(),
        ))
    }
}
