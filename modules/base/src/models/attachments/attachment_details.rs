use crisol_core::typed::Many2one;
use crisol_macros::extend;

use crate::models::Company;

#[extend(model = "ir.attachment", company = "company_id")]
pub struct AttachmentDetails {
    #[field(text)]
    pub description: Option<String>,
    #[field(string = "Company")]
    pub company_id: Many2one<Company>,
    #[field(
        string = "Access Token",
        help = "Token giving read access to this attachment through its link",
        sensitive,
        readonly
    )]
    pub access_token: Option<String>,
}
