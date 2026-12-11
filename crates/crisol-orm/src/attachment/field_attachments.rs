use std::collections::{BTreeMap, HashMap};

use crisol_core::{CrisolError, FieldDefinition, FieldKind, Value};
use sqlx::Row;

use super::StoredContent;
use crate::sql::{ColumnValues, SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError, Registry};

/// Binary and image fields as Odoo keeps them: no column, one `ir.attachment`
/// row per record and field (`res_model`, `res_field`, `res_id`) pointing at
/// the content by its `checksum`. The model is declared by `base`; this type
/// only relies on the columns of `REQUIRED_FIELDS`.
pub struct FieldAttachments;

impl FieldAttachments {
    pub const MODEL: &'static str = "ir.attachment";
    pub const TABLE: &'static str = "ir_attachment";
    pub(crate) const REQUIRED_FIELDS: [&'static str; 8] = [
        "name",
        "res_model",
        "res_field",
        "res_id",
        "type",
        "checksum",
        "file_size",
        "mimetype",
    ];
    /// `type` of attachments whose content is in the store.
    pub const BINARY_TYPE: &'static str = "binary";

    /// Fails when a model has binary fields but `ir.attachment` is missing
    /// or lacks one of the columns this type writes.
    pub fn validate(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        let owner = models.values().find_map(|schema| {
            schema
                .fields()
                .iter()
                .find(|field| field.kind.is_binary() && field.related.is_none())
                .map(|field| format!("{}.{}", schema.name, field.name))
        });
        let Some(owner) = owner else {
            return Ok(());
        };
        let Some(attachment) = models.get(Self::MODEL) else {
            return Err(CrisolError::InvalidDefinition(format!(
                "`{owner}` keeps its content in `{}`, which no module declares (install base)",
                Self::MODEL
            )));
        };
        match Self::REQUIRED_FIELDS
            .iter()
            .find(|name| !attachment.field(name).is_ok_and(|field| field.has_column()))
        {
            Some(missing) => Err(CrisolError::InvalidDefinition(format!(
                "`{}` needs a stored `{missing}` field to keep binary fields",
                Self::MODEL
            ))),
            None => Ok(()),
        }
    }

    /// The content references of `fields` for every record: one query.
    pub(crate) async fn read(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        fields: &[&FieldDefinition],
    ) -> Result<HashMap<(i64, String), String>, OrmError> {
        let mut parameters = SqlParameters::new();
        let model_parameter = parameters.push_text(model);
        let names: Vec<String> = fields.iter().map(|field| field.name.clone()).collect();
        let field_parameter =
            parameters.push_array(ColumnValues::Text(names.into_iter().map(Some).collect()));
        let id_parameter = parameters.push_ids(ids);
        let sql = format!(
            "SELECT \"res_id\", \"res_field\", \"checksum\" FROM {} \
             WHERE \"res_model\" = {model_parameter} AND \"res_field\" = ANY({field_parameter}) \
             AND \"res_id\" = ANY({id_parameter}) AND \"checksum\" IS NOT NULL",
            Self::table()?
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut references = HashMap::with_capacity(rows.len());
        for row in &rows {
            references.insert((row.try_get(0)?, row.try_get(1)?), row.try_get(2)?);
        }
        Ok(references)
    }

    /// Sets one field on many records: the previous attachments of those
    /// records and field are deleted, then one row per record is inserted
    /// when there is a content (`None` clears the field).
    pub async fn replace(
        environment: &mut Environment,
        model: &str,
        field_name: &str,
        ids: &[i64],
        content: Option<&StoredContent>,
    ) -> Result<(), OrmError> {
        let entries: Vec<(i64, Option<&StoredContent>)> =
            ids.iter().map(|id| (*id, content)).collect();
        Self::replace_each(environment, model, field_name, &entries).await
    }

    /// Sets one field with a value per record (a create of several rows).
    pub(crate) async fn replace_each(
        environment: &mut Environment,
        model: &str,
        field_name: &str,
        entries: &[(i64, Option<&StoredContent>)],
    ) -> Result<(), OrmError> {
        if entries.is_empty() {
            return Ok(());
        }
        let ids: Vec<i64> = entries.iter().map(|(id, _)| *id).collect();
        let mut parameters = SqlParameters::new();
        let model_parameter = parameters.push_text(model);
        let field_parameter = parameters.push_text(field_name);
        let id_parameter = parameters.push_ids(&ids);
        let delete = format!(
            "DELETE FROM {} WHERE \"res_model\" = {model_parameter} \
             AND \"res_field\" = {field_parameter} AND \"res_id\" = ANY({id_parameter})",
            Self::table()?
        );
        environment
            .execute(SqlStatement::new(delete, parameters))
            .await?;
        let filled: Vec<(i64, &StoredContent)> = entries
            .iter()
            .filter_map(|(id, content)| content.map(|content| (*id, content)))
            .collect();
        if filled.is_empty() {
            return Ok(());
        }
        let user = environment.context().user_id();
        let mut parameters = SqlParameters::new();
        let model_parameter = parameters.push_text(model);
        let field_parameter = parameters.push_text(field_name);
        let type_parameter = parameters.push_text(Self::BINARY_TYPE);
        let user_parameter = parameters.push_value(
            &FieldKind::Integer,
            &user.map_or(Value::Null, Value::Integer),
        )?;
        let ids = parameters.push_ids(&filled.iter().map(|(id, _)| *id).collect::<Vec<_>>());
        let checksums = parameters.push_array(ColumnValues::Text(
            filled
                .iter()
                .map(|(_, content)| Some(content.checksum.clone()))
                .collect(),
        ));
        let sizes = parameters.push_array(ColumnValues::Integer(
            filled
                .iter()
                .map(|(_, content)| Some(content.file_size))
                .collect(),
        ));
        let mimetypes = parameters.push_array(ColumnValues::Text(
            filled
                .iter()
                .map(|(_, content)| Some(content.mimetype.clone()))
                .collect(),
        ));
        let insert = format!(
            "INSERT INTO {} (\"name\", \"res_model\", \"res_field\", \"res_id\", \"type\", \
             \"checksum\", \"file_size\", \"mimetype\", \"create_uid\", \"write_uid\") \
             SELECT {field_parameter}, {model_parameter}, {field_parameter}, content.id, \
             {type_parameter}, content.checksum, content.file_size, content.mimetype, \
             {user_parameter}, {user_parameter} \
             FROM unnest({ids}, {checksums}, {sizes}, {mimetypes}) \
             AS content(id, checksum, file_size, mimetype)",
            Self::table()?
        );
        environment
            .execute(SqlStatement::new(insert, parameters))
            .await?;
        Ok(())
    }

    /// Deletes every attachment of deleted records, of their fields or not,
    /// as Odoo's `unlink` does. Nothing happens without `ir.attachment`.
    pub(crate) async fn delete_for_records(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        if model == Self::MODEL || !Self::is_installed(environment.registry()) {
            return Ok(());
        }
        let mut parameters = SqlParameters::new();
        let model_parameter = parameters.push_text(model);
        let id_parameter = parameters.push_ids(ids);
        let sql = format!(
            "DELETE FROM {} WHERE \"res_model\" = {model_parameter} AND \"res_id\" = ANY({id_parameter})",
            Self::table()?
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    /// `field != false` (or `= false` when `negate`): whether the record has
    /// an attachment for the field.
    pub(crate) fn exists_condition(
        schema: &ModelSchema,
        alias: &str,
        field: &FieldDefinition,
        negate: bool,
        parameters: &mut SqlParameters,
    ) -> Result<String, OrmError> {
        let model_parameter = parameters.push_text(&schema.name);
        let field_parameter = parameters.push_text(&field.name);
        let own_id = SqlIdentifier::qualified(alias, ModelSchema::ID)?;
        let negation = if negate { "NOT " } else { "" };
        Ok(format!(
            "{negation}EXISTS (SELECT 1 FROM {} WHERE \"res_model\" = {model_parameter} \
             AND \"res_field\" = {field_parameter} AND \"res_id\" = {own_id})",
            Self::table()?
        ))
    }

    pub(crate) fn is_installed(registry: &Registry) -> bool {
        registry.model(Self::MODEL).is_ok()
    }

    fn table() -> Result<String, OrmError> {
        Ok(SqlIdentifier::quote(Self::TABLE)?)
    }
}
