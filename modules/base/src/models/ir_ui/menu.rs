use crisol_core::typed::{Many2many, Many2one, One2many};
use crisol_macros::model;

use crate::models::{Group, WindowAction};

/// `ir.ui.menu`: the navigation tree of the web client.
#[model(name = "ir.ui.menu", description = "Menu", order = "sequence, id")]
pub struct Menu {
    pub id: i64,
    #[field(string = "Menu", help = "Label of the menu", required, translate)]
    pub name: String,
    #[field(
        string = "Parent menu",
        help = "Menu containing this one",
        on_delete = "cascade"
    )]
    pub parent_id: Many2one<Self>,
    #[field(
        string = "Child IDs",
        help = "Menus inside this one",
        inverse = "parent_id"
    )]
    pub child_id: One2many<Self>,
    #[field(help = "Lower appears first", default = 10)]
    pub sequence: i64,
    #[field(string = "Active", help = "Archived menus are hidden", default = true)]
    pub active: bool,
    #[field(string = "Action", help = "Action opened by the menu")]
    pub action_id: Many2one<WindowAction>,
    #[field(
        string = "App icon",
        help = "Lucide icon name shown on the home screen for root menus"
    )]
    pub web_icon: Option<String>,
    #[field(
        string = "App color",
        help = "Hex color of the app tile on the home screen"
    )]
    pub web_icon_color: Option<String>,
    #[field(
        string = "Groups",
        help = "Only these groups see the menu; empty means everyone",
        relation = "ir_ui_menu_group_rel",
        column = "menu_id",
        comodel_column = "gid"
    )]
    pub group_ids: Many2many<Group>,
}
