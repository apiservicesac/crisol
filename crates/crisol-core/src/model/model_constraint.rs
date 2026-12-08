use crate::{FieldValues, UserMessage};

/// Validates records after a create or write (Odoo `@api.constrains`).
/// It receives the affected records with their `id` and every declared
/// field; the message it refuses with reaches the user in their language
/// and rolls the whole operation back.
pub trait ModelConstraint: Send + Sync {
    fn check(&self, records: &[FieldValues]) -> Result<(), UserMessage>;
}
