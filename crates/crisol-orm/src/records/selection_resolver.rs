use std::collections::HashMap;

use crisol_core::{CrisolError, FieldDefinition, FieldKind, FieldValues, SelectionOption, Value};

use crate::{Environment, ModelSchema, OrmError, RecordSet, Registry};

#[derive(Default)]
pub struct SelectionResolver {
    known: HashMap<(String, String), Vec<SelectionOption>>,
}

impl SelectionResolver {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn options(
        &mut self,
        environment: &mut Environment,
        model: &str,
        field_name: &str,
    ) -> Result<Vec<SelectionOption>, OrmError> {
        let registry = environment.registry().clone();
        let (source_model, source) = Self::source(registry.model(model)?, &registry, field_name)?;
        let Some(method) = &source.selection_method else {
            return Ok(match &source.kind {
                FieldKind::Selection(options) => options.clone(),
                _ => Vec::new(),
            });
        };
        let key = (source_model.to_owned(), source.name.clone());
        if let Some(options) = self.known.get(&key) {
            return Ok(options.clone());
        }
        let answer = RecordSet::new(source_model, Vec::new())
            .call(environment, method, serde_json::json!({}))
            .await?;
        let options = Self::parse(&answer).ok_or_else(|| {
            CrisolError::InvalidDefinition(format!(
                "{source_model}.{method} must answer [[value, label], ...]"
            ))
        })?;
        self.known.insert(key, options.clone());
        Ok(options)
    }

    pub async fn check(
        &mut self,
        environment: &mut Environment,
        schema: &ModelSchema,
        values: &FieldValues,
    ) -> Result<(), OrmError> {
        for (field_name, value) in values.iter() {
            let Value::Text(text) = value else {
                continue;
            };
            let field = schema.field(field_name)?;
            if field.selection_method.is_none() || field.related.is_some() {
                continue;
            }
            let options = self.options(environment, &schema.name, field_name).await?;
            if !options.iter().any(|option| &option.value == text) {
                return Err(CrisolError::Validation(format!(
                    "`{text}` is not an option of `{}.{field_name}`",
                    schema.name
                ))
                .into());
            }
        }
        Ok(())
    }

    fn source<'a>(
        schema: &'a ModelSchema,
        registry: &'a Registry,
        field_name: &str,
    ) -> Result<(&'a str, &'a FieldDefinition), OrmError> {
        let field = schema.field(field_name)?;
        let Some(related) = &field.related else {
            return Ok((&schema.name, field));
        };
        let mut current = schema;
        let (last, links) = related
            .path
            .split_last()
            .ok_or_else(|| CrisolError::UnknownField {
                model: schema.name.clone(),
                field: field_name.to_owned(),
            })?;
        for link in links {
            let comodel = current.field(link)?.kind.comodel().unwrap_or_default();
            current = registry.model(comodel)?;
        }
        Self::source(current, registry, last)
    }

    fn parse(answer: &serde_json::Value) -> Option<Vec<SelectionOption>> {
        answer
            .as_array()?
            .iter()
            .map(|pair| {
                let pair = pair.as_array()?;
                Some(SelectionOption::new(
                    pair.first()?.as_str()?,
                    pair.get(1)?.as_str()?,
                ))
            })
            .collect()
    }
}
