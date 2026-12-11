use crate::{CrisolError, FieldValues};

pub trait FieldInverse: Send + Sync {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError>;
}
