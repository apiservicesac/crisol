use crisol_macros::model;
use crisol_orm::FieldAccessLevel;

#[model(
    name = "crisol.field.access",
    description = "Field access",
    order = "model, field, id"
)]
pub struct FieldPermission {
    pub id: i64,
    #[field(string = "Active", help = "Only active entries count", default = true)]
    pub active: bool,
    #[field(
        string = "Model",
        help = "Technical name of the model",
        required,
        index
    )]
    pub model: String,
    #[field(string = "Field Name", help = "Technical name of the field", required)]
    pub field: String,
    #[field(
        string = "Access",
        help = "Hidden fields are left out of reads, views and exports; read-only fields refuse writes",
        selection,
        required,
        default = FieldAccessLevel::Hidden
    )]
    pub level: FieldAccessLevel,
}

impl FieldPermission {
    pub const GROUP_ID: &'static str = "group_id";
    pub const USER_ID: &'static str = "user_id";
}
