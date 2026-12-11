use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::{GrantOperationFlag, Group, User};

#[model(
    name = "crisol.grant",
    description = "Permission",
    order = "model, effect, id"
)]
pub struct Grant {
    pub id: i64,
    #[field(
        string = "Name",
        help = "Description of the permission",
        required,
        translate
    )]
    pub name: String,
    #[field(
        string = "Active",
        help = "Only active permissions count",
        default = true
    )]
    pub active: bool,
    #[field(
        string = "Model",
        help = "Technical name of the model, or * for every model",
        required,
        index
    )]
    pub model: String,
    #[field(
        string = "Effect",
        help = "Allow grants access; Restrict keeps only the records in scope; Deny forbids the records in scope",
        selection = [("allow", "Allow"), ("restrict", "Restrict"), ("deny", "Deny")],
        required,
        default = "allow"
    )]
    pub effect: String,
    #[field(
        string = "Group",
        help = "Group the permission applies to",
        index,
        on_delete = "cascade"
    )]
    pub group_id: Many2one<Group>,
    #[field(
        string = "User",
        help = "User the permission applies to; without group nor user it applies to everyone",
        index,
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
    #[field(
        string = "Operations",
        help = "Comma separated: read, create, write, unlink, archive, export, import, print, a named operation, or * for all",
        required
    )]
    pub operations: String,
    #[field(
        string = "Read",
        help = "Read the records",
        compute = GrantOperationFlag::READ,
        inverse = GrantOperationFlag::READ,
        depends = ["operations"]
    )]
    pub perm_read: bool,
    #[field(
        string = "Create",
        help = "Create records",
        compute = GrantOperationFlag::CREATE,
        inverse = GrantOperationFlag::CREATE,
        depends = ["operations"]
    )]
    pub perm_create: bool,
    #[field(
        string = "Write",
        help = "Change the records",
        compute = GrantOperationFlag::WRITE,
        inverse = GrantOperationFlag::WRITE,
        depends = ["operations"]
    )]
    pub perm_write: bool,
    #[field(
        string = "Delete",
        help = "Delete the records",
        compute = GrantOperationFlag::UNLINK,
        inverse = GrantOperationFlag::UNLINK,
        depends = ["operations"]
    )]
    pub perm_unlink: bool,
    #[field(
        string = "Archive",
        help = "Archive and restore the records",
        compute = GrantOperationFlag::ARCHIVE,
        inverse = GrantOperationFlag::ARCHIVE,
        depends = ["operations"]
    )]
    pub perm_archive: bool,
    #[field(
        string = "Export",
        help = "Export the records",
        compute = GrantOperationFlag::EXPORT,
        inverse = GrantOperationFlag::EXPORT,
        depends = ["operations"]
    )]
    pub perm_export: bool,
    #[field(
        string = "Import",
        help = "Import records",
        compute = GrantOperationFlag::IMPORT,
        inverse = GrantOperationFlag::IMPORT,
        depends = ["operations"]
    )]
    pub perm_import: bool,
    #[field(
        string = "Print",
        help = "Print the records",
        compute = GrantOperationFlag::PRINT,
        inverse = GrantOperationFlag::PRINT,
        depends = ["operations"]
    )]
    pub perm_print: bool,
    #[field(
        string = "Scope",
        help = "Records the permission covers",
        selection = [
            ("all", "All records"),
            ("company", "Current company"),
            ("own", "Own records"),
            ("related", "Following a related document")
        ],
        required,
        default = "all"
    )]
    pub scope: String,
    #[field(
        string = "Related field",
        help = "Many2one whose record decides, for the related scope"
    )]
    pub related_field: Option<String>,
    #[field(
        string = "Domain",
        help = "JSON domain further limiting the records; ${user_id}, ${company_id}, ${company_ids}, ${partner_id}, ${group_ids} and ${today} are replaced",
        text
    )]
    pub domain: Option<String>,
    #[field(string = "Note", help = "Why the permission exists", text)]
    pub note: Option<String>,
    #[field(
        string = "Imported From",
        help = "The kind of access file row the permission was imported from",
        selection = [
            ("model_access", "Model access row"),
            ("record_rule", "Record rule"),
            ("access", "Access row")
        ],
        readonly
    )]
    pub imported_from: Option<String>,
}
