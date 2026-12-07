use crisol_core::typed::{Many2many, Many2one};
use crisol_macros::model;

use crate::models::{User, WindowAction};

/// `ir.filters`: searches saved from the search panel (Favorites), for some
/// users or shared with everyone, one of them applied by default.
#[model(
    name = "ir.filters",
    description = "Filters",
    order = "model_id, name, id desc"
)]
pub struct Filter {
    pub id: i64,
    #[field(string = "Filter Name", help = "Name shown under Favorites", required)]
    pub name: String,
    #[field(
        string = "Users",
        help = "The users the filter is shared with. If empty, the filter is shared with all users.",
        relation = "ir_filters_res_users_rel",
        column = "ir_filters_id",
        comodel_column = "res_users_id"
    )]
    pub user_ids: Many2many<User>,
    #[field(
        string = "Domain",
        help = "JSON domain of the search",
        text,
        required,
        default = "[]"
    )]
    pub domain: String,
    #[field(
        string = "Context",
        help = "JSON context of the search, with its grouping",
        text,
        required,
        default = "{}"
    )]
    pub context: String,
    #[field(
        string = "Sort",
        help = "JSON list of the sort orders",
        required,
        default = "[]"
    )]
    pub sort: String,
    #[field(
        string = "Model",
        help = "Technical name of the model searched",
        required,
        index
    )]
    pub model_id: String,
    #[field(
        string = "Default Filter",
        help = "Applied when the action opens",
        default = false
    )]
    pub is_default: bool,
    #[field(
        string = "Action",
        help = "The menu action this filter applies to. When left empty the filter applies to \
                all menus for this model.",
        on_delete = "cascade"
    )]
    pub action_id: Many2one<WindowAction>,
    #[field(
        string = "Active",
        help = "Archived filters are hidden",
        default = true
    )]
    pub active: bool,
}
