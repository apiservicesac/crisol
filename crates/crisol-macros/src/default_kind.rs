use syn::{ExprPath, LitBool, LitStr};

use crate::dynamic_default::DynamicDefault;

pub(crate) enum DefaultKind {
    Text(LitStr),
    Boolean(LitBool),
    Integer(i64),
    Float(f64),
    Option(ExprPath),
    Dynamic(DynamicDefault),
}
