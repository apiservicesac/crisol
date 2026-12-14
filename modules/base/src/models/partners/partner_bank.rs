use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::{
    Bank, BankAccountType, Company, Country, CountryState, Currency, Partner,
    SanitizedAccountNumber,
};

#[model(
    name = "res.partner.bank",
    description = "Bank Accounts",
    company = "company_id",
    order = "sequence, id",
    rec_name = "acc_number",
    unique = "sanitized_acc_number, partner_id"
)]
pub struct PartnerBank {
    pub id: i64,
    #[field(
        string = "Active",
        help = "Archived accounts are hidden",
        default = true
    )]
    pub active: bool,
    #[field(
        string = "Account Number",
        help = "Number of the account, as the bank writes it",
        required
    )]
    pub acc_number: String,
    #[field(
        string = "Clearing Number",
        help = "Clearing number of the bank branch"
    )]
    pub clearing_number: Option<String>,
    #[field(
        string = "Sanitized Account Number",
        help = "Account number without spaces nor punctuation, used to find duplicates",
        compute = SanitizedAccountNumber,
        store,
        depends = ["acc_number"],
        index
    )]
    pub sanitized_acc_number: Option<String>,
    #[field(
        string = "Account Holder Name",
        help = "Account holder name, in case it is different than the name of the Account Holder"
    )]
    pub acc_holder_name: Option<String>,
    #[field(
        string = "Account Holder",
        help = "Contact or company owning the account",
        required,
        index,
        on_delete = "cascade"
    )]
    pub partner_id: Many2one<Partner>,
    #[field(
        string = "Send Money",
        help = "This account can be used for outgoing payments",
        default = false
    )]
    pub allow_out_payment: bool,
    #[field(string = "Bank", help = "Bank holding the account")]
    pub bank_id: Many2one<Bank>,
    #[field(string = "Bank Name", related = "bank_id.name")]
    pub bank_name: Option<String>,
    #[field(string = "Bank Identifier Code", related = "bank_id.bic")]
    pub bank_bic: Option<String>,
    #[field(
        string = "Sequence",
        help = "Order of the accounts of a contact",
        default = 10
    )]
    pub sequence: i64,
    #[field(string = "Currency", help = "Currency of the account")]
    pub currency_id: Many2one<Currency>,
    #[field(string = "Company", related = "partner_id.company_id", store)]
    pub company_id: Many2one<Company>,
    #[field(string = "Notes", help = "Internal notes about the account", text)]
    pub note: Option<String>,
    #[field(
        string = "Type",
        help = "Bank account type: Normal, or another one a localization adds; inferred from the account number.",
        selection = [("bank", "Normal")],
        compute = BankAccountType,
        depends = ["acc_number"]
    )]
    pub account_type: Option<String>,
    #[field(
        string = "Street",
        help = "Street of the account holder, as some banks ask for transfers"
    )]
    pub street: Option<String>,
    #[field(string = "Street 2")]
    pub street2: Option<String>,
    #[field(string = "ZIP")]
    pub zip: Option<String>,
    #[field(string = "City")]
    pub city: Option<String>,
    #[field(string = "State", on_delete = "restrict")]
    pub state_id: Option<Many2one<CountryState>>,
    #[field(string = "Country", on_delete = "restrict")]
    pub country_id: Option<Many2one<Country>>,
}
