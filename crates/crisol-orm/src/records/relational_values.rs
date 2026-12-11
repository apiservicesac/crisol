use crisol_core::FieldValues;

pub(crate) struct RelationalValues {
    pub(crate) children: Vec<(String, Vec<FieldValues>)>,
    pub(crate) links: Vec<(String, Vec<i64>)>,
    pub(crate) contents: Vec<(String, Option<String>)>,
}
