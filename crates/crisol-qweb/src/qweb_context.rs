use std::sync::Arc;

use crate::{CompiledTemplate, QwebFuture, QwebRecords, QwebValue};

/// What a template reaches outside its variables: templates by name,
/// records and their fields, formatting and the user's groups. The ORM
/// gives one; tests give their own.
pub trait QwebContext: Send {
    /// The compiled template named by an external identifier, in the
    /// current language (`t-call`).
    fn template<'a>(&'a mut self, name: &'a str) -> QwebFuture<'a, Arc<CompiledTemplate>>;

    /// `records.name`: a field of a single record (a relation as records).
    fn attribute<'a>(
        &'a mut self,
        records: &'a QwebRecords,
        name: &'a str,
    ) -> QwebFuture<'a, QwebValue>;

    /// A function that is not a builtin (`format_date`…); `None` when unknown.
    fn function<'a>(
        &'a mut self,
        name: &'a str,
        arguments: Vec<QwebValue>,
        keywords: Vec<(String, QwebValue)>,
    ) -> QwebFuture<'a, Option<QwebValue>>;

    /// A method of a recordset templates may call; `None` when unknown.
    fn method<'a>(
        &'a mut self,
        records: &'a QwebRecords,
        name: &'a str,
        arguments: Vec<QwebValue>,
    ) -> QwebFuture<'a, Option<QwebValue>>;

    /// `t-field`: the field of a single record as HTML, formatted by its
    /// type or by the `widget` of `options`; `None` when it is empty.
    fn field<'a>(
        &'a mut self,
        records: &'a QwebRecords,
        field_name: &'a str,
        options: &'a QwebValue,
    ) -> QwebFuture<'a, Option<String>>;

    /// `t-out` with a `widget` option: the value formatted as HTML.
    fn widget<'a>(
        &'a mut self,
        value: &'a QwebValue,
        options: &'a QwebValue,
    ) -> QwebFuture<'a, Option<String>>;

    /// Whether the user passes a `groups` attribute (`base.group_user,!base.group_portal`).
    fn has_groups<'a>(&'a mut self, groups: &'a str) -> QwebFuture<'a, bool>;

    /// The language templates and fields are rendered in.
    fn language(&self) -> String;

    /// Switches the language (`t-lang`).
    fn set_language(&mut self, language: &str);
}
