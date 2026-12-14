use crisol_core::typed::{Html, Many2many, Many2one};
use crisol_macros::model;
use crisol_module_base::models::{Group, User};

#[model(
    name = "digest.tip",
    description = "Digest Tips",
    order = "sequence, id"
)]
pub struct DigestTip {
    pub id: i64,
    #[field(string = "Name", translate)]
    pub name: Option<String>,
    #[field(
        string = "Sequence",
        default = 1,
        help = "Used to display digest tip in email template base on order"
    )]
    pub sequence: i64,
    #[field(string = "Tip description", translate)]
    pub tip_description: Option<Html>,
    #[field(
        string = "Authorized Group",
        help = "Only the users of this group receive the tip"
    )]
    pub group_id: Option<Many2one<Group>>,
    #[field(
        string = "Recipients",
        relation = "digest_tip_res_users_rel",
        column = "tip_id",
        comodel_column = "user_id",
        help = "Users having already received this tip"
    )]
    pub user_ids: Many2many<User>,
}
