use crate::{FieldValues, UserMessage};

pub trait ModelConstraint: Send + Sync {
    fn check(&self, records: &[FieldValues]) -> Result<(), UserMessage>;
}
