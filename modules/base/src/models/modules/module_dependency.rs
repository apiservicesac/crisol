use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::InstalledModule;

/// `ir.module.module.dependency`: a module another one depends on.
#[model(
    name = "ir.module.module.dependency",
    description = "Module dependency",
    order = "name",
    unique = "module_id, name"
)]
pub struct ModuleDependency {
    pub id: i64,
    #[field(
        string = "Name",
        help = "Technical name of the module depended on",
        required,
        index
    )]
    pub name: String,
    #[field(
        string = "Module",
        help = "Module that depends on the other one",
        required,
        index,
        on_delete = "cascade"
    )]
    pub module_id: Many2one<InstalledModule>,
    #[field(string = "Dependency", help = "The module depended on, once known")]
    pub depend_id: Many2one<InstalledModule>,
}
