use crisol_core::CodeTerm;

use crate::responses::ValueLabeler;

pub struct ServerMessages;

impl ServerMessages {
    pub const ALL: [CodeTerm; 4] = [
        ValueLabeler::EMPTY,
        ValueLabeler::YES,
        ValueLabeler::NO,
        ValueLabeler::FILE,
    ];
}
