use crisol_core::FieldValues;

use crate::records::RelationalValues;

pub(crate) struct PreparedRows {
    pub rows: Vec<FieldValues>,
    pub relational: Vec<RelationalValues>,
    pub given: Vec<Vec<String>>,
}
