use crisol_core::typed::One2many;
use crisol_loader::ReflectedField;
use crisol_macros::extend;
use crisol_security::FieldPermission;

#[extend(model = ReflectedField::NAME)]
pub struct ReflectedFieldAccess {
    #[field(
        string = "Access",
        help = "Who the field is hidden from or read-only for",
        inverse = "field_id"
    )]
    pub access_ids: One2many<FieldPermission>,
}
