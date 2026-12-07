use crisol_core::typed::One2many;
use crisol_macros::model;

use crate::models::ReflectedField;

/// `ir.model`: one record per model of the registry, written at every
/// install and update; its translatable `name` is the model's label.
#[model(
    name = "ir.model",
    description = "Models",
    order = "model",
    unique = "model",
    rec_name = "name"
)]
pub struct ReflectedModel {
    pub id: i64,
    #[field(
        string = "Model Description",
        help = "Label of the model",
        required,
        translate
    )]
    pub name: String,
    #[field(string = "Model", help = "Technical name, e.g. res.partner", required)]
    pub model: String,
    #[field(
        string = "Order",
        help = "Default order of its records",
        default = "id"
    )]
    pub order: String,
    #[field(string = "Fields", help = "Fields of the model", inverse = "model_id")]
    pub field_id: One2many<ReflectedField>,
    #[field(
        string = "Type",
        help = "Base models come from modules; custom ones are created in the database",
        selection = [("manual", "Custom Object"), ("base", "Base Object")],
        default = "base"
    )]
    pub state: String,
    #[field(
        string = "Transient Model",
        help = "Whether this model is transient or not",
        default = false
    )]
    pub transient: bool,
    #[field(
        string = "In Apps",
        help = "List of modules in which the object is defined or inherited"
    )]
    pub modules: Option<String>,
}
