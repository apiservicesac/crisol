use crisol_macros::model;

#[model(
    name = "ir.actions.act_url",
    description = "Action URL",
    order = "name, id"
)]
pub struct UrlAction {
    pub id: i64,
    #[field(string = "Action Name", required, translate)]
    pub name: String,
    #[field(
        string = "Action URL",
        help = "Link the action opens: an https address or a path of this server",
        required,
        text
    )]
    pub url: String,
    #[field(
        string = "Action Target",
        help = "New Window opens the link in a new tab, This Window replaces the page, Download saves the file",
        selection = [("new", "New Window"), ("self", "This Window"), ("download", "Download")],
        default = "new",
        required
    )]
    pub target: String,
}
