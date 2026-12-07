use crisol_core::typed::{Many2one, One2many};
use crisol_macros::model;

use crate::models::{FieldPermission, ReflectedModel, ReflectedSelection};

/// `ir.model.fields`: one record per field of every model, written at
/// every install and update; `field_description` and `help` are the
/// translatable label and tooltip the client shows.
#[model(
    name = "ir.model.fields",
    description = "Fields",
    order = "model, name",
    unique = "model, name",
    rec_name = "field_description"
)]
pub struct ReflectedField {
    pub id: i64,
    #[field(string = "Field Name", help = "Technical name, e.g. city", required)]
    pub name: String,
    #[field(string = "Model Name", help = "Technical name of the model", required)]
    pub model: String,
    #[field(
        string = "Model",
        help = "Model the field belongs to",
        required,
        on_delete = "cascade"
    )]
    pub model_id: Many2one<ReflectedModel>,
    #[field(
        string = "Field Label",
        help = "Label of the field",
        required,
        translate
    )]
    pub field_description: String,
    #[field(string = "Field Help", help = "Tooltip of the field", text, translate)]
    pub help: Option<String>,
    #[field(
        string = "Field Type",
        help = "char, many2one, selection, ...",
        required
    )]
    pub ttype: String,
    #[field(string = "Related Model", help = "Comodel of relational fields")]
    pub relation: Option<String>,
    #[field(string = "Required", help = "A value is mandatory", default = false)]
    pub required: bool,
    #[field(
        string = "Readonly",
        help = "The client cannot change it",
        default = false
    )]
    pub readonly: bool,
    #[field(
        string = "Translatable",
        help = "One value per language",
        default = false
    )]
    pub translate: bool,
    #[field(
        string = "Type",
        help = "Base fields come from modules; custom ones are created in the database",
        selection = [("manual", "Custom Field"), ("base", "Base Field")],
        default = "base"
    )]
    pub state: String,
    #[field(
        string = "Stored",
        help = "Whether the value is stored in the database.",
        default = true
    )]
    pub store: bool,
    #[field(
        string = "Indexed",
        help = "Whether the field is indexed in the database.",
        default = false
    )]
    pub index: bool,
    #[field(
        string = "On Delete",
        help = "On delete property for many2one fields",
        selection = [("cascade", "Cascade"), ("set null", "Set NULL"), ("restrict", "Restrict")]
    )]
    pub on_delete: Option<String>,
    #[field(
        string = "Related Field Name",
        help = "For one2many fields, the field on the target model that implement the opposite many2one relationship"
    )]
    pub relation_field: Option<String>,
    #[field(
        string = "Relation Table",
        help = "Used for custom many2many fields to define a custom relation table name"
    )]
    pub relation_table: Option<String>,
    #[field(
        string = "Column 1",
        help = "Column referring to the record in the model table"
    )]
    pub column1: Option<String>,
    #[field(
        string = "Column 2",
        help = "Column referring to the record in the comodel table"
    )]
    pub column2: Option<String>,
    #[field(
        string = "Related Field Definition",
        help = "The corresponding related field, if any. This must be a dot-separated list of field names."
    )]
    pub related: Option<String>,
    #[field(
        string = "Dependencies",
        help = "Dependencies of a computed field, comma separated"
    )]
    pub depends: Option<String>,
    #[field(
        string = "In Apps",
        help = "List of modules in which the field is defined"
    )]
    pub modules: Option<String>,
    #[field(
        string = "Selection Options",
        help = "Options of selection fields",
        inverse = "field_id"
    )]
    pub selection_ids: One2many<ReflectedSelection>,
    #[field(
        string = "Access",
        help = "Who the field is hidden from or read-only for",
        inverse = "field_id"
    )]
    pub access_ids: One2many<FieldPermission>,
}
