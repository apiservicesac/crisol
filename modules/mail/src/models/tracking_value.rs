use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::{Currency, ReflectedField};

use super::Message;

/// `mail.tracking.value`: one field's value before and after a change,
/// logged on a message, stored by kind as Odoo does (a many2one keeps its
/// id and its name, a selection its label).
#[model(
    name = "mail.tracking.value",
    unaudited,
    description = "Mail Tracking Value",
    order = "id"
)]
pub struct TrackingValue {
    pub id: i64,
    #[field(string = "Field", on_delete = "set_null", index, readonly)]
    pub field_id: Option<Many2one<ReflectedField>>,
    #[field(string = "Removed field information")]
    pub field_info: Option<serde_json::Value>,
    #[field(string = "Old Value Integer", readonly)]
    pub old_value_integer: Option<i64>,
    #[field(string = "Old Value Float", readonly)]
    pub old_value_float: Option<f64>,
    #[field(string = "Old Value Char", readonly)]
    pub old_value_char: Option<String>,
    #[field(string = "Old Value Text", text, readonly)]
    pub old_value_text: Option<String>,
    #[field(string = "Old Value DateTime", readonly)]
    pub old_value_datetime: Option<DateTime<Utc>>,
    #[field(string = "New Value Integer", readonly)]
    pub new_value_integer: Option<i64>,
    #[field(string = "New Value Float", readonly)]
    pub new_value_float: Option<f64>,
    #[field(string = "New Value Char", readonly)]
    pub new_value_char: Option<String>,
    #[field(string = "New Value Text", text, readonly)]
    pub new_value_text: Option<String>,
    #[field(string = "New Value Datetime", readonly)]
    pub new_value_datetime: Option<DateTime<Utc>>,
    #[field(
        string = "Currency",
        on_delete = "set_null",
        readonly,
        help = "Used to display the currency when tracking monetary values"
    )]
    pub currency_id: Option<Many2one<Currency>>,
    #[field(string = "Message ID", required, index, on_delete = "cascade")]
    pub mail_message_id: Many2one<Message>,
}
