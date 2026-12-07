use crisol_core::CodeTerm;

use crate::serialization::ValueLabeler;

/// The server messages that are not data, exported as `code:` entries of
/// the `base` translations.
pub struct ServerMessages;

impl ServerMessages {
    pub const ALL: [CodeTerm; 4] = [
        ValueLabeler::EMPTY,
        ValueLabeler::YES,
        ValueLabeler::NO,
        ValueLabeler::FILE,
    ];
}
