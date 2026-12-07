use crisol_core::typed::{Html, Many2one};
use crisol_core::{CodeTerm, CrisolError, FieldValues, Value};
use crisol_macros::{methods, model};

use crate::models::ReflectedModel;

/// `ir.actions.act_window`: opens a model in the web client.
#[model(
    name = "ir.actions.act_window",
    description = "Window action",
    order = "name",
    unique = "path"
)]
pub struct WindowAction {
    pub id: i64,
    #[field(
        string = "Action name",
        help = "Title shown in breadcrumbs",
        required,
        translate
    )]
    pub name: String,
    #[field(
        string = "Action Description",
        help = "Optional help text for the users with a description of the target view, \
                such as its usage and purpose",
        translate
    )]
    pub help: Option<Html>,
    #[field(
        string = "Path to show in the URL",
        help = "Readable segment of the web client URL: /crisol/<path>",
        required
    )]
    pub path: String,
    #[field(string = "Model", help = "Model the action opens", required)]
    pub res_model: String,
    #[field(
        string = "View modes",
        help = "Comma separated: kanban,list,form",
        default = "list,form"
    )]
    pub view_mode: String,
    #[field(
        string = "Domain",
        help = "JSON domain filtering the records",
        text,
        default = "[]"
    )]
    pub domain: String,
    #[field(
        string = "Context",
        help = "JSON context with defaults",
        text,
        default = "{}"
    )]
    pub context: String,
    #[field(
        string = "Target Window",
        help = "New Window opens the action in a dialog, as wizards",
        selection = [("current", "Current Window"), ("new", "New Window")],
        default = "current"
    )]
    pub target: String,
    #[field(
        string = "Binding Model",
        help = "Setting a value makes this action available in the sidebar for the given model.",
        index,
        on_delete = "cascade"
    )]
    pub binding_model_id: Many2one<ReflectedModel>,
}

#[methods]
impl WindowAction {
    pub const INVALID_PATH: CodeTerm = CodeTerm::new(
        "base",
        "The path should contain only lowercase alphanumeric characters, underscore, \
         and dash, and it should start with a letter.",
        file!(),
    );
    pub const RESERVED_MODEL_PREFIX: CodeTerm =
        CodeTerm::new("base", "'m-' is a reserved prefix.", file!());
    pub const RESERVED_ACTION_PREFIX: CodeTerm =
        CodeTerm::new("base", "'action-' is a reserved prefix.", file!());
    pub const RESERVED_NEW: CodeTerm = CodeTerm::new(
        "base",
        "'new' is reserved, and can not be used as path.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 4] = [
        Self::INVALID_PATH,
        Self::RESERVED_MODEL_PREFIX,
        Self::RESERVED_ACTION_PREFIX,
        Self::RESERVED_NEW,
    ];

    /// Odoo's rule for action paths: `[a-z][a-z0-9_-]*`, without the
    /// segments the web client gives another meaning.
    #[constraint(fields = ["path"])]
    fn check_path(records: &[FieldValues]) -> Result<(), CrisolError> {
        let violation = records
            .iter()
            .filter_map(|record| record.get("path").and_then(Value::as_text))
            .find_map(Self::path_violation);
        match violation {
            Some(term) => Err(CrisolError::Validation(term.source.to_owned())),
            None => Ok(()),
        }
    }

    fn path_violation(path: &str) -> Option<CodeTerm> {
        let mut characters = path.chars();
        let well_formed = characters
            .next()
            .is_some_and(|first| first.is_ascii_lowercase())
            && characters.all(|character| {
                character.is_ascii_lowercase()
                    || character.is_ascii_digit()
                    || character == '_'
                    || character == '-'
            });
        if !well_formed {
            Some(Self::INVALID_PATH)
        } else if path.starts_with("m-") {
            Some(Self::RESERVED_MODEL_PREFIX)
        } else if path.starts_with("action-") {
            Some(Self::RESERVED_ACTION_PREFIX)
        } else if path == "new" {
            Some(Self::RESERVED_NEW)
        } else {
            None
        }
    }
}
