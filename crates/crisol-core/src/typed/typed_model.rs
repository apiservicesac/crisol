use crate::{CrisolError, FieldValues};

pub trait TypedModel: Sized {
    const MODEL: &'static str;
    const FIELD_NAMES: &'static [&'static str];

    fn from_values(values: &FieldValues) -> Result<Self, CrisolError>;
}
