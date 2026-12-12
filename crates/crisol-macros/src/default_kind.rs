use syn::{LitBool, LitStr};

use crate::dynamic_default::DynamicDefault;

pub(crate) enum DefaultKind {
    Text(LitStr),
    Boolean(LitBool),
    Integer(i64),
    Float(f64),
    Dynamic(DynamicDefault),
}
