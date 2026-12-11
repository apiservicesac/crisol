use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crisol_core::{
    Domain, FieldComputation, FieldDefinition, FieldIndex, FieldKind, FieldValues, OnDelete, Value,
};
use crisol_orm::sql::TranslatedText;
use crisol_orm::{Environment, ModelSchema, SearchOptions};

use super::ReflectionCleaner;
use crate::{ExternalIdentifier, ExternalIdentifierStore, InstallReport, LoaderError};

/// Writes the registry into `ir.model`, `ir.model.fields` and
/// `ir.model.fields.selection` at every install and update, with Odoo's
/// external identifiers (`base.model_res_partner`,
/// `base.field_res_partner__city`, `base.selection__res_partner__type__contact`)
/// in every module that declares or extends the model or the field. Labels
/// are written in `en_US`; the `.po` files translate them like any record.
/// The rows of models, fields and options that left the registry are
/// deleted (`ReflectionCleaner`).
pub struct ModelReflector;

impl ModelReflector {
    pub const MODEL_MODEL: &'static str = "ir.model";
    pub const FIELD_MODEL: &'static str = "ir.model.fields";
    pub const SELECTION_MODEL: &'static str = "ir.model.fields.selection";

    /// Does nothing when the registry has no reflection models (no `base`).
    pub(crate) async fn reflect(
        environment: &mut Environment,
        report: &mut InstallReport,
    ) -> Result<(), LoaderError> {
        if environment.registry().model(Self::SELECTION_MODEL).is_err() {
            return Ok(());
        }
        let language = environment.context().language().to_owned();
        environment
            .context_mut()
            .set_language(TranslatedText::SOURCE_LANGUAGE);
        let reflected = Self::reflect_registry(environment, report).await;
        environment.context_mut().set_language(&language);
        reflected
    }

    pub(crate) fn model_xml_name(model: &str) -> String {
        format!("model_{}", model.replace('.', "_"))
    }

    pub(crate) fn field_xml_name(model: &str, field: &str) -> String {
        format!("field_{}__{field}", model.replace('.', "_"))
    }

    pub(crate) fn selection_xml_name(model: &str, field: &str, value: &str) -> String {
        format!(
            "selection__{}__{field}__{}",
            model.replace('.', "_"),
            value.replace(['.', ' '], "_").to_lowercase()
        )
    }

    async fn reflect_registry(
        environment: &mut Environment,
        report: &mut InstallReport,
    ) -> Result<(), LoaderError> {
        let registry = environment.registry().clone();
        let schemas: Vec<&ModelSchema> = registry.models().collect();
        let mut identifiers = Vec::new();
        let (mut stale_models, mut stale_fields, mut stale_options) =
            (Vec::new(), Vec::new(), Vec::new());
        let model_ids =
            Self::reflect_models(environment, &schemas, &mut identifiers, &mut stale_models)
                .await?;
        let field_ids = Self::reflect_fields(
            environment,
            &schemas,
            &model_ids,
            &mut identifiers,
            &mut stale_fields,
        )
        .await?;
        Self::reflect_selections(
            environment,
            &schemas,
            &field_ids,
            &mut identifiers,
            &mut stale_options,
        )
        .await?;
        ExternalIdentifierStore::register_all(environment, &identifiers).await?;
        for (model, stale) in [
            (Self::SELECTION_MODEL, stale_options),
            (Self::FIELD_MODEL, stale_fields),
            (Self::MODEL_MODEL, stale_models),
        ] {
            report.reflection_removed += stale.len();
            for (id, reason) in ReflectionCleaner::remove(environment, model, &stale).await? {
                report.reflection_removed -= 1;
                report.orphans_kept.push((format!("{model}({id})"), reason));
            }
        }
        Ok(())
    }

    /// One `ir.model` per model, named in every module that declares or extends it.
    async fn reflect_models(
        environment: &mut Environment,
        schemas: &[&ModelSchema],
        identifiers: &mut Vec<(ExternalIdentifier, &'static str, i64)>,
        stale: &mut Vec<i64>,
    ) -> Result<HashMap<String, i64>, LoaderError> {
        let model_ids = Self::synchronize(
            environment,
            Self::MODEL_MODEL,
            &["model", "name", "order", "modules"],
            |row| row.get("model").and_then(Value::as_text).map(str::to_owned),
            schemas
                .iter()
                .map(|schema| {
                    let values = FieldValues::new()
                        .with("model", schema.name.as_str())
                        .with("name", schema.description.as_str())
                        .with("order", schema.order.as_str())
                        .with("modules", schema.modules.join(", "));
                    (schema.name.clone(), values)
                })
                .collect(),
            stale,
        )
        .await?;
        for schema in schemas {
            for module in &schema.modules {
                identifiers.push((
                    ExternalIdentifier {
                        module: module.clone(),
                        name: Self::model_xml_name(&schema.name),
                    },
                    Self::MODEL_MODEL,
                    model_ids[&schema.name],
                ));
            }
        }

        Ok(model_ids)
    }

    /// One `ir.model.fields` per field, named in every module that declares it.
    async fn reflect_fields(
        environment: &mut Environment,
        schemas: &[&ModelSchema],
        model_ids: &HashMap<String, i64>,
        identifiers: &mut Vec<(ExternalIdentifier, &'static str, i64)>,
        stale: &mut Vec<i64>,
    ) -> Result<HashMap<(String, String), i64>, LoaderError> {
        let mut desired_fields = Vec::new();
        for schema in schemas {
            for field in schema.fields() {
                let help = if field.help.is_empty() {
                    Value::Null
                } else {
                    Value::from(field.help.as_str())
                };
                let relation = field.kind.comodel().map_or(Value::Null, Value::from);
                let values = FieldValues::new()
                    .with("name", field.name.as_str())
                    .with("model", schema.name.as_str())
                    .with("model_id", model_ids[&schema.name])
                    .with("field_description", field.string.as_str())
                    .with("help", help)
                    .with("ttype", field.kind.type_name())
                    .with("relation", relation)
                    .with("required", field.required)
                    .with(
                        "readonly",
                        field.readonly || ModelSchema::is_magic(&field.name),
                    )
                    .with("translate", field.translation.is_translated())
                    .with("store", Self::stored(field))
                    .with("index", field.index != FieldIndex::None)
                    .with("related", Self::related_path(field))
                    .with("depends", Self::dependencies(field))
                    .with("modules", schema.field_modules(&field.name).join(", "));
                let values = Self::with_relation_details(values, &field.kind);
                desired_fields.push(((schema.name.clone(), field.name.clone()), values));
            }
        }
        let field_ids = Self::synchronize(
            environment,
            Self::FIELD_MODEL,
            &[
                "name",
                "model",
                "model_id",
                "field_description",
                "help",
                "ttype",
                "relation",
                "required",
                "readonly",
                "translate",
                "store",
                "index",
                "on_delete",
                "relation_field",
                "relation_table",
                "column1",
                "column2",
                "related",
                "depends",
                "modules",
            ],
            |row| {
                let model = row.get("model").and_then(Value::as_text)?;
                let name = row.get("name").and_then(Value::as_text)?;
                Some((model.to_owned(), name.to_owned()))
            },
            desired_fields,
            stale,
        )
        .await?;

        for schema in schemas {
            for field in schema.fields() {
                let field_key = (schema.name.clone(), field.name.clone());
                for module in schema.field_modules(&field.name) {
                    identifiers.push((
                        ExternalIdentifier {
                            module: module.clone(),
                            name: Self::field_xml_name(&schema.name, &field.name),
                        },
                        Self::FIELD_MODEL,
                        field_ids[&field_key],
                    ));
                }
            }
        }
        Ok(field_ids)
    }

    /// One `ir.model.fields.selection` per option of a selection field.
    async fn reflect_selections(
        environment: &mut Environment,
        schemas: &[&ModelSchema],
        field_ids: &HashMap<(String, String), i64>,
        identifiers: &mut Vec<(ExternalIdentifier, &'static str, i64)>,
        stale: &mut Vec<i64>,
    ) -> Result<(), LoaderError> {
        let registry = environment.registry().clone();
        let mut desired_options = Vec::new();
        for schema in schemas {
            for field in schema.fields() {
                let field_key = (schema.name.clone(), field.name.clone());
                let FieldKind::Selection(options) = &field.kind else {
                    continue;
                };
                for (position, option) in options.iter().enumerate() {
                    let values = FieldValues::new()
                        .with("field_id", field_ids[&field_key])
                        .with("value", option.value.as_str())
                        .with("name", option.label.as_str())
                        .with("sequence", position as i64);
                    desired_options.push((
                        (field_ids[&field_key], option.value.clone()),
                        values,
                        (schema.name.clone(), field.name.clone()),
                    ));
                }
            }
        }
        let option_ids = Self::synchronize(
            environment,
            Self::SELECTION_MODEL,
            &["field_id", "value", "name", "sequence"],
            |row| {
                let field_id = row.get("field_id").and_then(Value::as_integer)?;
                let value = row.get("value").and_then(Value::as_text)?;
                Some((field_id, value.to_owned()))
            },
            desired_options
                .iter()
                .map(|(key, values, _)| (key.clone(), values.clone()))
                .collect(),
            stale,
        )
        .await?;
        for ((field_id, value), _, (model, field_name)) in &desired_options {
            let Some(schema) = registry.model(model).ok() else {
                continue;
            };
            for module in schema.field_modules(field_name) {
                identifiers.push((
                    ExternalIdentifier {
                        module: module.clone(),
                        name: Self::selection_xml_name(model, field_name, value),
                    },
                    Self::SELECTION_MODEL,
                    option_ids[&(*field_id, value.clone())],
                ));
            }
        }
        Ok(())
    }

    /// Whether the field keeps its value in the database: a column, a
    /// relation table or an attachment.
    fn stored(field: &FieldDefinition) -> bool {
        match &field.kind {
            FieldKind::One2many { .. } => false,
            FieldKind::Many2many { .. } | FieldKind::Binary | FieldKind::Image { .. } => {
                field.related.is_none()
            }
            _ => field.has_column(),
        }
    }

    fn related_path(field: &FieldDefinition) -> Value {
        match &field.related {
            Some(related) if related.delegated_through.is_none() => {
                Value::from(related.path.join("."))
            }
            _ => Value::Null,
        }
    }

    fn dependencies(field: &FieldDefinition) -> Value {
        match &field.computation {
            Some(FieldComputation::SameRecord { depends, .. }) => Value::from(depends.join(", ")),
            Some(FieldComputation::Aggregate(aggregate)) => {
                Value::from(aggregate.relation_field.as_str())
            }
            None => Value::Null,
        }
    }

    /// `on_delete`, `relation_field`, `relation_table`, `column1` and
    /// `column2`, set for the relational kinds that have them.
    fn with_relation_details(values: FieldValues, kind: &FieldKind) -> FieldValues {
        let (on_delete, relation_field, relation_table, column1, column2) = match kind {
            FieldKind::Many2one { on_delete, .. } => (
                Value::from(match on_delete {
                    OnDelete::Cascade => "cascade",
                    OnDelete::SetNull => "set null",
                    OnDelete::Restrict => "restrict",
                }),
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
            ),
            FieldKind::One2many { inverse, .. } => (
                Value::Null,
                Value::from(inverse.as_str()),
                Value::Null,
                Value::Null,
                Value::Null,
            ),
            FieldKind::Many2many {
                relation,
                column,
                comodel_column,
                ..
            } => (
                Value::Null,
                Value::Null,
                Value::from(relation.as_str()),
                Value::from(column.as_str()),
                Value::from(comodel_column.as_str()),
            ),
            _ => (
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
            ),
        };
        values
            .with("on_delete", on_delete)
            .with("relation_field", relation_field)
            .with("relation_table", relation_table)
            .with("column1", column1)
            .with("column2", column2)
    }

    /// Creates the missing records in one batch and writes the ones that
    /// changed; returns the id of every desired record by its key.
    async fn synchronize<Key: Clone + Eq + Hash>(
        environment: &mut Environment,
        model: &str,
        fields: &[&str],
        key_of: impl Fn(&FieldValues) -> Option<Key>,
        desired: Vec<(Key, FieldValues)>,
        stale: &mut Vec<i64>,
    ) -> Result<HashMap<Key, i64>, LoaderError> {
        let rows = environment
            .search_read(model, &Domain::all(), fields, &SearchOptions::new())
            .await?;
        let mut existing = HashMap::with_capacity(rows.len());
        for row in rows {
            if let (Some(key), Some(id)) = (key_of(&row), row.get("id").and_then(Value::as_integer))
            {
                existing.insert(key, (id, row));
            }
        }
        let desired_keys: HashSet<&Key> = desired.iter().map(|(key, _)| key).collect();
        stale.extend(
            existing
                .iter()
                .filter(|(key, _)| !desired_keys.contains(key))
                .map(|(_, (id, _))| *id),
        );
        let mut ids = HashMap::with_capacity(desired.len());
        let mut missing = Vec::new();
        for (key, values) in desired {
            match existing.get(&key) {
                Some((id, row)) => {
                    let changed = values
                        .iter()
                        .any(|(name, value)| row.get(name).unwrap_or(&Value::Null) != value);
                    if changed {
                        environment
                            .browse(model, vec![*id])
                            .write(environment, values)
                            .await?;
                    }
                    ids.insert(key, *id);
                }
                None => missing.push((key, values)),
            }
        }
        if !missing.is_empty() {
            let (keys, values): (Vec<Key>, Vec<FieldValues>) = missing.into_iter().unzip();
            let created = environment.create(model, values).await?;
            ids.extend(keys.into_iter().zip(created.ids().iter().copied()));
        }
        Ok(ids)
    }
}
