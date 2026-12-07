use crisol_core::FieldValues;

/// Values split out of a row before the INSERT: relations and binary contents.
pub(crate) struct RelationalValues {
    pub(crate) children: Vec<(String, Vec<FieldValues>)>,
    pub(crate) links: Vec<(String, Vec<i64>)>,
    pub(crate) contents: Vec<(String, Option<String>)>,
}
