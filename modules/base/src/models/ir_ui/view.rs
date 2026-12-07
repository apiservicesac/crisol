use crisol_core::typed::{Many2one, One2many};
use crisol_macros::model;

use crate::models::{ViewMode, ViewType};

/// `ir.ui.view`: XML views, QWeb templates (`type` `qweb`, no model) and
/// the extensions other modules apply to them. Archived views are left out
/// when views are resolved.
#[model(name = "ir.ui.view", description = "View", order = "priority, id")]
pub struct View {
    pub id: i64,
    #[field(string = "View name", help = "Descriptive name", required)]
    pub name: String,
    #[field(help = "Model the view displays; QWeb templates have none", index)]
    pub model: Option<String>,
    #[field(
        string = "Inherited view",
        help = "View this one extends",
        on_delete = "cascade"
    )]
    pub inherit_id: Many2one<View>,
    #[field(string = "Sequence", help = "Lower applies first", default = 16)]
    pub priority: i64,
    #[field(
        string = "View Type",
        help = "Kind of view, taken from the root element of its architecture",
        selection = [
            ("list", "List"),
            ("form", "Form"),
            ("kanban", "Kanban"),
            ("search", "Search"),
            ("qweb", "QWeb")
        ],
        compute = ViewType,
        store,
        depends = ["arch_db"]
    )]
    pub r#type: Option<String>,
    #[field(
        string = "View inheritance mode",
        help = "Only applies if this view inherits from an other one (inherit_id is not False/Null). \
                * if extension (default), if this view is requested the closest primary view is \
                looked up (via inherit_id), then all views inheriting from it with this view's \
                model are applied \
                * if primary, the closest primary view is fully resolved (even if it uses a \
                different model than this one), then this view's inheritance specs \
                (<xpath/>) are applied, and the result is used as if it were this view's actual \
                arch.",
        selection = [("primary", "Base view"), ("extension", "Extension View")],
        compute = ViewMode,
        store,
        depends = ["inherit_id"]
    )]
    pub mode: Option<String>,
    #[field(
        string = "Active",
        help = "If this view is inherited, \
                * if True, the view always extends its parent \
                * if False, the view currently does not extend its parent but can be enabled",
        default = true
    )]
    pub active: bool,
    #[field(
        string = "Views which inherit from this one",
        help = "Extensions of this view",
        inverse = "inherit_id"
    )]
    pub inherit_children_ids: One2many<View>,
    #[field(
        string = "Arch Blob",
        help = "XML of the view or of the extension, translated term by term; \
                data files write it as `arch`",
        text,
        required,
        translate = "terms"
    )]
    pub arch_db: String,
}
