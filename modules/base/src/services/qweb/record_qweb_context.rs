use std::collections::HashMap;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use crisol_core::{BoxFuture, CrisolError, Domain, DomainOperator, FieldKind, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_qweb::{CompiledTemplate, QwebContext, QwebError, QwebRecords, QwebValue, ValueDisplay};
use crisol_security::{UserContext, UserContextLoader};
use serde_json::json;

use crate::services::{LanguageFormats, QwebFieldFormatter, QwebTemplateStore, QwebValueConverter};

/// What QWeb templates reach through the ORM: templates of `ir.ui.view`,
/// fields of records read with the user's rights (each field read for every
/// record of the same model met so far, as Odoo's prefetching does), the
/// `ir.qweb.field` formatting and the user's groups.
pub struct RecordQwebContext<'e> {
    environment: &'e mut Environment,
    known_ids: HashMap<String, Vec<i64>>,
    values: HashMap<(String, i64, String), QwebValue>,
    contents: HashMap<(String, i64, String), QwebValue>,
    formats: HashMap<String, LanguageFormats>,
    user: Option<UserContext>,
    failure: Option<OrmError>,
}

impl<'e> RecordQwebContext<'e> {
    /// Most records whose field is read in one query.
    pub const PREFETCH_LIMIT: usize = 1000;
    pub const DISPLAY_NAME: &'static str = "display_name";
    /// `record._fields`: the names of the model's fields (`'company_id' in o._fields`).
    pub const FIELDS: &'static str = "_fields";

    pub fn new(environment: &'e mut Environment) -> Self {
        Self {
            environment,
            known_ids: HashMap::new(),
            values: HashMap::new(),
            contents: HashMap::new(),
            formats: HashMap::new(),
            user: None,
            failure: None,
        }
    }

    /// Records whose fields are read together with the ones read next.
    pub fn remember(&mut self, records: &QwebRecords) {
        let known = self.known_ids.entry(records.model.to_string()).or_default();
        for id in records.ids.iter() {
            if !known.contains(id) {
                known.push(*id);
            }
        }
    }

    /// The ORM error that stopped the rendering, when there was one.
    pub fn take_failure(&mut self) -> Option<OrmError> {
        self.failure.take()
    }

    fn fail(&mut self, error: OrmError) -> QwebError {
        let message = error.to_string();
        self.failure = Some(error);
        QwebError::Context(message)
    }

    async fn read_attribute(
        &mut self,
        records: &QwebRecords,
        name: &str,
    ) -> Result<QwebValue, OrmError> {
        let registry = self.environment.registry().clone();
        let schema = registry.model(&records.model)?;
        if name == Self::FIELDS {
            return Ok(QwebValue::list(
                schema
                    .fields()
                    .iter()
                    .map(|field| QwebValue::from(field.name.as_str()))
                    .collect(),
            ));
        }
        if name == Self::DISPLAY_NAME && schema.field(name).is_err() {
            let names = self
                .environment
                .display_names(&records.model, &records.ids)
                .await?;
            return Ok(records
                .ids
                .first()
                .and_then(|id| names.get(id))
                .map_or(QwebValue::Boolean(false), |name| {
                    QwebValue::from(name.as_str())
                }));
        }
        let field = schema.field(name).map_err(|_| {
            CrisolError::Validation(format!(
                "'{}' object has no attribute '{name}'",
                records.model
            ))
        })?;
        let id = match records.ids.as_slice() {
            [] => return Ok(QwebValueConverter::convert(field, Value::Null)),
            [id] => *id,
            _ => {
                return Err(CrisolError::Validation(format!(
                    "Expected singleton: {}",
                    ValueDisplay::text(&QwebValue::Records(records.clone()))
                ))
                .into());
            }
        };
        let model = records.model.to_string();
        let key = (model.clone(), id, name.to_owned());
        if !self.values.contains_key(&key) {
            let mut ids: Vec<i64> = self
                .known_ids
                .get(&model)
                .filter(|known| known.contains(&id))
                .map(|known| {
                    known
                        .iter()
                        .filter(|other| {
                            !self
                                .values
                                .contains_key(&(model.clone(), **other, name.to_owned()))
                        })
                        .take(Self::PREFETCH_LIMIT)
                        .copied()
                        .collect()
                })
                .unwrap_or_default();
            if !ids.contains(&id) {
                ids.push(id);
            }
            let rows = self
                .environment
                .browse(&model, ids)
                .read(self.environment, &[name])
                .await?;
            for row in rows {
                let Some(row_id) = row.get("id").and_then(Value::as_integer) else {
                    continue;
                };
                let value = QwebValueConverter::convert(
                    field,
                    row.get(name).cloned().unwrap_or(Value::Null),
                );
                if let QwebValue::Records(linked) = &value {
                    self.remember(linked);
                }
                self.values
                    .insert((model.clone(), row_id, name.to_owned()), value);
            }
        }
        let value = self.values.get(&key).cloned().ok_or_else(|| {
            OrmError::from(CrisolError::Validation(format!(
                "Record {model}({id}) does not exist."
            )))
        })?;
        match (&field.kind, value) {
            (FieldKind::Binary | FieldKind::Image { .. }, QwebValue::Text(reference)) => {
                self.content(&key, &reference).await
            }
            (_, value) => Ok(value),
        }
    }

    /// A binary or image field's content in base64, as Odoo gives it to
    /// templates (`image_data_uri(company.logo)`); reads give its reference.
    async fn content(
        &mut self,
        key: &(String, i64, String),
        reference: &str,
    ) -> Result<QwebValue, OrmError> {
        if let Some(content) = self.contents.get(key) {
            return Ok(content.clone());
        }
        let Some(store) = self.environment.attachment_store().cloned() else {
            return Ok(QwebValue::Boolean(false));
        };
        let content = QwebValue::from(STANDARD.encode(store.load(reference).await?));
        self.contents.insert(key.clone(), content.clone());
        Ok(content)
    }

    async fn formats(&mut self) -> Result<LanguageFormats, OrmError> {
        let language = self.environment.language().to_owned();
        if let Some(formats) = self.formats.get(&language) {
            return Ok(formats.clone());
        }
        let formats = LanguageFormats::load(self.environment, &language).await?;
        self.formats.insert(language, formats.clone());
        Ok(formats)
    }

    async fn format_field(
        &mut self,
        records: &QwebRecords,
        field_name: &str,
        options: &QwebValue,
    ) -> Result<Option<String>, OrmError> {
        let value = self.read_attribute(records, field_name).await?;
        let registry = self.environment.registry().clone();
        let schema = registry.model(&records.model)?;
        let formats = self.formats().await?;
        match schema.field(field_name) {
            Ok(field) => {
                QwebFieldFormatter::field(
                    self.environment,
                    &formats,
                    field,
                    records,
                    &value,
                    options,
                )
                .await
            }
            Err(_) => QwebFieldFormatter::widget(self.environment, &formats, &value, options).await,
        }
    }

    async fn format_widget(
        &mut self,
        value: &QwebValue,
        options: &QwebValue,
    ) -> Result<Option<String>, OrmError> {
        let formats = self.formats().await?;
        QwebFieldFormatter::widget(self.environment, &formats, value, options).await
    }

    /// Odoo's QWeb helpers: `format_date`, `format_datetime`,
    /// `format_amount`, `is_html_empty` and `image_data_uri`.
    async fn call_function(
        &mut self,
        name: &str,
        arguments: &[QwebValue],
    ) -> Result<Option<QwebValue>, OrmError> {
        let argument =
            |position: usize| arguments.get(position).cloned().unwrap_or(QwebValue::None);
        let formats = self.formats().await?;
        Ok(Some(match name {
            "format_date" => match argument(0) {
                QwebValue::Date(date) => QwebValue::from(match argument(1).as_text() {
                    Some(format) => date.format(format).to_string(),
                    None => formats.date(date),
                }),
                QwebValue::DateTime(moment) => {
                    let local = QwebFieldFormatter::local_time(self.environment, moment).await?;
                    QwebValue::from(formats.date(local.date()))
                }
                _ => QwebValue::from(""),
            },
            "format_datetime" => match argument(0) {
                QwebValue::DateTime(moment) => {
                    let local = QwebFieldFormatter::local_time(self.environment, moment).await?;
                    QwebValue::from(match argument(2).as_text() {
                        Some(format) => local.format(format).to_string(),
                        None => formats.datetime(local),
                    })
                }
                _ => QwebValue::from(""),
            },
            "format_amount" => QwebValue::from(
                QwebFieldFormatter::monetary(
                    self.environment,
                    &formats,
                    &argument(0),
                    &argument(1),
                )
                .await?,
            ),
            "is_html_empty" => QwebValue::Boolean(Self::is_html_empty(&argument(0))),
            "image_data_uri" => match argument(0) {
                value if !value.is_truthy() => QwebValue::from(""),
                value => {
                    let content = ValueDisplay::text(&value);
                    QwebValue::from(format!(
                        "data:{};base64,{content}",
                        QwebFieldFormatter::image_mime(&content)
                    ))
                }
            },
            _ => return Ok(None),
        }))
    }

    /// Whether HTML shows nothing: no text and no image.
    fn is_html_empty(value: &QwebValue) -> bool {
        let html = match value {
            value if !value.is_truthy() => return true,
            other => ValueDisplay::text(other),
        };
        if html.contains("<img") {
            return false;
        }
        let mut text = String::new();
        let mut inside_tag = false;
        for character in html.chars() {
            match character {
                '<' => inside_tag = true,
                '>' => inside_tag = false,
                other if !inside_tag => text.push(other),
                _ => {}
            }
        }
        text.replace("&nbsp;", " ").trim().is_empty()
    }

    async fn call_method(
        &mut self,
        records: &QwebRecords,
        name: &str,
    ) -> Result<Option<QwebValue>, OrmError> {
        if !matches!(name, "sorted" | "exists") {
            return Ok(None);
        }
        let domain = Domain::condition("id", DomainOperator::In, json!(records.ids.as_slice()));
        let found = self
            .environment
            .search(&records.model, &domain, &SearchOptions::new())
            .await?;
        Ok(Some(QwebValue::Records(
            records.browse(found.ids().to_vec()),
        )))
    }

    /// Odoo's `groups="a,b,!c"`: one of the groups without `!` (when there
    /// are some) and none of those with it. The superuser passes.
    async fn user_has_groups(&mut self, groups: &str) -> Result<bool, OrmError> {
        let Some(user_id) = self.environment.user_id() else {
            return Ok(true);
        };
        if self.user.is_none() {
            let user = UserContextLoader::load(self.environment, user_id)
                .await
                .map_err(|error| CrisolError::Validation(error.to_string()))?;
            self.user = Some(user);
        }
        let Some(user) = &self.user else {
            return Ok(false);
        };
        let (excluded, required): (Vec<&str>, Vec<&str>) = groups
            .split(',')
            .map(str::trim)
            .filter(|group| !group.is_empty())
            .partition(|group| group.starts_with('!'));
        Ok(
            (required.is_empty() || required.iter().any(|group| user.has_group(group)))
                && !excluded.iter().any(|group| user.has_group(&group[1..])),
        )
    }
}

impl QwebContext for RecordQwebContext<'_> {
    fn template<'a>(
        &'a mut self,
        name: &'a str,
    ) -> BoxFuture<'a, Result<Arc<CompiledTemplate>, QwebError>> {
        Box::pin(async move {
            let language = self.environment.language().to_owned();
            let template = QwebTemplateStore::compiled(self.environment, name, &language).await;
            template.map_err(|error| self.fail(error))
        })
    }

    fn attribute<'a>(
        &'a mut self,
        records: &'a QwebRecords,
        name: &'a str,
    ) -> BoxFuture<'a, Result<QwebValue, QwebError>> {
        Box::pin(async move {
            let value = self.read_attribute(records, name).await;
            value.map_err(|error| self.fail(error))
        })
    }

    fn function<'a>(
        &'a mut self,
        name: &'a str,
        arguments: Vec<QwebValue>,
        _keywords: Vec<(String, QwebValue)>,
    ) -> BoxFuture<'a, Result<Option<QwebValue>, QwebError>> {
        Box::pin(async move {
            let value = self.call_function(name, &arguments).await;
            value.map_err(|error| self.fail(error))
        })
    }

    fn method<'a>(
        &'a mut self,
        records: &'a QwebRecords,
        name: &'a str,
        _arguments: Vec<QwebValue>,
    ) -> BoxFuture<'a, Result<Option<QwebValue>, QwebError>> {
        Box::pin(async move {
            let value = self.call_method(records, name).await;
            value.map_err(|error| self.fail(error))
        })
    }

    fn field<'a>(
        &'a mut self,
        records: &'a QwebRecords,
        field_name: &'a str,
        options: &'a QwebValue,
    ) -> BoxFuture<'a, Result<Option<String>, QwebError>> {
        Box::pin(async move {
            let html = self.format_field(records, field_name, options).await;
            html.map_err(|error| self.fail(error))
        })
    }

    fn widget<'a>(
        &'a mut self,
        value: &'a QwebValue,
        options: &'a QwebValue,
    ) -> BoxFuture<'a, Result<Option<String>, QwebError>> {
        Box::pin(async move {
            let html = self.format_widget(value, options).await;
            html.map_err(|error| self.fail(error))
        })
    }

    fn has_groups<'a>(&'a mut self, groups: &'a str) -> BoxFuture<'a, Result<bool, QwebError>> {
        Box::pin(async move {
            let passes = self.user_has_groups(groups).await;
            passes.map_err(|error| self.fail(error))
        })
    }

    fn language(&self) -> String {
        self.environment.language().to_owned()
    }

    fn set_language(&mut self, language: &str) {
        self.environment.set_language(language);
    }
}
