use std::sync::Arc;

use crisol_core::BoxFuture;

use crate::{CompiledTemplate, QwebError, QwebRecords, QwebValue};

pub trait QwebContext: Send {
    fn template<'a>(
        &'a mut self,
        name: &'a str,
    ) -> BoxFuture<'a, Result<Arc<CompiledTemplate>, QwebError>>;

    fn attribute<'a>(
        &'a mut self,
        records: &'a QwebRecords,
        name: &'a str,
    ) -> BoxFuture<'a, Result<QwebValue, QwebError>>;

    fn function<'a>(
        &'a mut self,
        name: &'a str,
        arguments: Vec<QwebValue>,
        keywords: Vec<(String, QwebValue)>,
    ) -> BoxFuture<'a, Result<Option<QwebValue>, QwebError>>;

    fn method<'a>(
        &'a mut self,
        records: &'a QwebRecords,
        name: &'a str,
        arguments: Vec<QwebValue>,
    ) -> BoxFuture<'a, Result<Option<QwebValue>, QwebError>>;

    fn field<'a>(
        &'a mut self,
        records: &'a QwebRecords,
        field_name: &'a str,
        options: &'a QwebValue,
    ) -> BoxFuture<'a, Result<Option<String>, QwebError>>;

    fn widget<'a>(
        &'a mut self,
        value: &'a QwebValue,
        options: &'a QwebValue,
    ) -> BoxFuture<'a, Result<Option<String>, QwebError>>;

    fn has_groups<'a>(&'a mut self, groups: &'a str) -> BoxFuture<'a, Result<bool, QwebError>>;

    fn language(&self) -> String;

    fn set_language(&mut self, language: &str);
}
