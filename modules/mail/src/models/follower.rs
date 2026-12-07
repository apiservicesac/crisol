use crisol_core::typed::{Many2many, Many2one};
use crisol_macros::model;
use crisol_module_base::models::Partner;

use super::MessageSubtype;

/// `mail.followers`: a contact following a record, told of the messages of
/// the subtypes it chose.
#[model(
    name = "mail.followers",
    unaudited,
    description = "Document Followers",
    rec_name = "partner_id",
    unique = "res_model, res_id, partner_id"
)]
pub struct Follower {
    pub id: i64,
    #[field(string = "Related Document Model Name", required, index)]
    pub res_model: String,
    #[field(string = "Related Document ID", index, model_field = "res_model")]
    pub res_id: Option<i64>,
    #[field(string = "Related Partner", required, index, on_delete = "cascade")]
    pub partner_id: Many2one<Partner>,
    #[field(
        string = "Subtype",
        help = "Message subtypes followed, meaning subtypes that will be pushed onto the user's Wall.",
        relation = "mail_followers_mail_message_subtype_rel",
        column = "mail_followers_id",
        comodel_column = "mail_message_subtype_id"
    )]
    pub subtype_ids: Many2many<MessageSubtype>,
    #[field(string = "Name", related = "partner_id.name")]
    pub name: Option<String>,
    #[field(string = "Email", related = "partner_id.email")]
    pub email: Option<String>,
    #[field(string = "Is Active", related = "partner_id.active")]
    pub is_active: bool,
}
