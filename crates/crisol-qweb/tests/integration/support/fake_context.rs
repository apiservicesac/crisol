use std::collections::HashMap;
use std::sync::Arc;

use crisol_core::BoxFuture;
use crisol_qweb::{
    CompiledTemplate, QwebContext, QwebError, QwebRecords, QwebValue, TemplateCompiler,
    ValueDisplay,
};
use crisol_views::XmlDocumentParser;

/// Templates, records and groups held in memory.
#[derive(Default)]
pub(crate) struct FakeContext {
    templates: HashMap<(String, String), Arc<CompiledTemplate>>,
    records: HashMap<(String, i64), Vec<(String, QwebValue)>>,
    groups: Vec<String>,
    language: String,
}

impl FakeContext {
    pub(crate) fn new() -> Self {
        Self {
            language: "en_US".to_owned(),
            ..Self::default()
        }
    }

    pub(crate) fn template(mut self, name: &str, arch: &str) -> Self {
        self.add_template("en_US", name, arch);
        self
    }

    pub(crate) fn translated_template(mut self, language: &str, name: &str, arch: &str) -> Self {
        self.add_template(language, name, arch);
        self
    }

    pub(crate) fn record(mut self, model: &str, id: i64, fields: Vec<(&str, QwebValue)>) -> Self {
        self.records.insert(
            (model.to_owned(), id),
            fields
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value))
                .collect(),
        );
        self
    }

    pub(crate) fn group(mut self, group: &str) -> Self {
        self.groups.push(group.to_owned());
        self
    }

    pub(crate) fn compiled(&self, name: &str) -> Arc<CompiledTemplate> {
        self.templates[&("en_US".to_owned(), name.to_owned())].clone()
    }

    fn add_template(&mut self, language: &str, name: &str, arch: &str) {
        let arch = XmlDocumentParser::parse_keeping_whitespace(arch).unwrap();
        let compiled = TemplateCompiler::compile(name, &arch).unwrap();
        self.templates
            .insert((language.to_owned(), name.to_owned()), Arc::new(compiled));
    }

    fn value(&self, records: &QwebRecords, name: &str) -> Result<QwebValue, QwebError> {
        let [id] = records.ids.as_slice() else {
            return Err(QwebError::Context("expected a single record".to_owned()));
        };
        self.records
            .get(&(records.model.to_string(), *id))
            .and_then(|fields| fields.iter().find(|(field, _)| field == name))
            .map(|(_, value)| value.clone())
            .ok_or_else(|| QwebError::Context(format!("no field {name}")))
    }
}

impl QwebContext for FakeContext {
    fn template<'a>(
        &'a mut self,
        name: &'a str,
    ) -> BoxFuture<'a, Result<Arc<CompiledTemplate>, QwebError>> {
        Box::pin(async move {
            self.templates
                .get(&(self.language.clone(), name.to_owned()))
                .or_else(|| self.templates.get(&("en_US".to_owned(), name.to_owned())))
                .cloned()
                .ok_or_else(|| QwebError::UnknownTemplate(name.to_owned()))
        })
    }

    fn attribute<'a>(
        &'a mut self,
        records: &'a QwebRecords,
        name: &'a str,
    ) -> BoxFuture<'a, Result<QwebValue, QwebError>> {
        Box::pin(async move { self.value(records, name) })
    }

    fn function<'a>(
        &'a mut self,
        name: &'a str,
        arguments: Vec<QwebValue>,
        _keywords: Vec<(String, QwebValue)>,
    ) -> BoxFuture<'a, Result<Option<QwebValue>, QwebError>> {
        Box::pin(async move {
            Ok(match name {
                "format_amount" => Some(QwebValue::from(format!(
                    "S/ {}",
                    ValueDisplay::text(&arguments[0])
                ))),
                _ => None,
            })
        })
    }

    fn method<'a>(
        &'a mut self,
        records: &'a QwebRecords,
        name: &'a str,
        _arguments: Vec<QwebValue>,
    ) -> BoxFuture<'a, Result<Option<QwebValue>, QwebError>> {
        Box::pin(async move {
            Ok(match name {
                "sorted" => {
                    let mut ids = records.ids.to_vec();
                    ids.sort();
                    Some(QwebValue::Records(records.browse(ids)))
                }
                _ => None,
            })
        })
    }

    fn field<'a>(
        &'a mut self,
        records: &'a QwebRecords,
        field_name: &'a str,
        options: &'a QwebValue,
    ) -> BoxFuture<'a, Result<Option<String>, QwebError>> {
        Box::pin(async move {
            let value = self.value(records, field_name)?;
            if value.is_none_or_false() {
                return Ok(None);
            }
            Ok(Some(
                match options.get("widget").and_then(QwebValue::as_text) {
                    Some(widget) => format!("[{widget}]{}", ValueDisplay::html(&value)),
                    None => ValueDisplay::html(&value),
                },
            ))
        })
    }

    fn widget<'a>(
        &'a mut self,
        value: &'a QwebValue,
        options: &'a QwebValue,
    ) -> BoxFuture<'a, Result<Option<String>, QwebError>> {
        Box::pin(async move {
            let widget = options
                .get("widget")
                .map(ValueDisplay::text)
                .unwrap_or_default();
            Ok(Some(format!("[{widget}]{}", ValueDisplay::html(value))))
        })
    }

    fn has_groups<'a>(&'a mut self, groups: &'a str) -> BoxFuture<'a, Result<bool, QwebError>> {
        Box::pin(async move {
            Ok(groups
                .split(',')
                .any(|group| self.groups.iter().any(|own| own == group.trim())))
        })
    }

    fn language(&self) -> String {
        self.language.clone()
    }

    fn set_language(&mut self, language: &str) {
        self.language = language.to_owned();
    }
}
