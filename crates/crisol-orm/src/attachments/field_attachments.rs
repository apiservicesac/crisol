use std::collections::{BTreeMap, HashMap};

use crisol_core::{CrisolError, FieldDefinition, FieldKind};
use sqlx::Row;

use super::{Attachment, AttachmentKind, StoredContent};
use crate::sql::{ColumnValues, SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError, Registry};

pub(crate) struct FieldAttachments;

impl FieldAttachments {
    pub(crate) fn validate(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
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
        if models.contains_key(Attachment::NAME) {
            return Ok(());
        }
        Err(CrisolError::InvalidDefinition(format!(
            "`{owner}` keeps its content in `{}`, which no module declares (install base)",
            Attachment::NAME
        )))
    }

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
        let [
            res_id_column,
            res_field_column,
            checksum_column,
            res_model_column,
        ] = SqlIdentifier::quote_all([
            Attachment::FIELD_RES_ID,
            Attachment::FIELD_RES_FIELD,
            Attachment::FIELD_CHECKSUM,
            Attachment::FIELD_RES_MODEL,
        ])?;
        let sql = format!(
            "SELECT {res_id_column}, {res_field_column}, {checksum_column} FROM {} \
             WHERE {res_model_column} = {model_parameter} AND {res_field_column} = ANY({field_parameter}) \
             AND {res_id_column} = ANY({id_parameter}) AND {checksum_column} IS NOT NULL",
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

    pub(crate) async fn replace(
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
        let [res_model_column, res_field_column, res_id_column] = SqlIdentifier::quote_all([
            Attachment::FIELD_RES_MODEL,
            Attachment::FIELD_RES_FIELD,
            Attachment::FIELD_RES_ID,
        ])?;
        let delete = format!(
            "DELETE FROM {} WHERE {res_model_column} = {model_parameter} \
             AND {res_field_column} = {field_parameter} AND {res_id_column} = ANY({id_parameter})",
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
        let user = environment.context().user_value();
        let mut parameters = SqlParameters::new();
        let model_parameter = parameters.push_text(model);
        let field_parameter = parameters.push_text(field_name);
        let type_parameter = parameters.push_text(AttachmentKind::Binary.code());
        let user_parameter = parameters.push_value(&FieldKind::Integer, &user)?;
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
        let [
            name_column,
            res_model_column,
            res_field_column,
            res_id_column,
            type_column,
            checksum_column,
            file_size_column,
            mimetype_column,
            create_uid_column,
            write_uid_column,
        ] = SqlIdentifier::quote_all([
            Attachment::FIELD_NAME,
            Attachment::FIELD_RES_MODEL,
            Attachment::FIELD_RES_FIELD,
            Attachment::FIELD_RES_ID,
            Attachment::FIELD_TYPE,
            Attachment::FIELD_CHECKSUM,
            Attachment::FIELD_FILE_SIZE,
            Attachment::FIELD_MIMETYPE,
            ModelSchema::CREATE_UID,
            ModelSchema::WRITE_UID,
        ])?;
        let insert = format!(
            "INSERT INTO {} ({name_column}, {res_model_column}, {res_field_column}, {res_id_column}, {type_column}, \
             {checksum_column}, {file_size_column}, {mimetype_column}, {create_uid_column}, {write_uid_column}) \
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

    pub(crate) async fn delete_for_records(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        if model == Attachment::NAME || !Self::is_installed(environment.registry()) {
            return Ok(());
        }
        let mut parameters = SqlParameters::new();
        let model_parameter = parameters.push_text(model);
        let id_parameter = parameters.push_ids(ids);
        let [res_model_column, res_id_column] =
            SqlIdentifier::quote_all([Attachment::FIELD_RES_MODEL, Attachment::FIELD_RES_ID])?;
        let sql = format!(
            "DELETE FROM {} WHERE {res_model_column} = {model_parameter} AND {res_id_column} = ANY({id_parameter})",
            Self::table()?
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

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
        let [res_model_column, res_field_column, res_id_column] = SqlIdentifier::quote_all([
            Attachment::FIELD_RES_MODEL,
            Attachment::FIELD_RES_FIELD,
            Attachment::FIELD_RES_ID,
        ])?;
        Ok(format!(
            "{negation}EXISTS (SELECT 1 FROM {} WHERE {res_model_column} = {model_parameter} \
             AND {res_field_column} = {field_parameter} AND {res_id_column} = {own_id})",
            Self::table()?
        ))
    }

    pub(crate) fn is_installed(registry: &Registry) -> bool {
        registry.model(Attachment::NAME).is_ok()
    }

    fn table() -> Result<String, OrmError> {
        Ok(SqlIdentifier::quote(Attachment::TABLE)?)
    }
}
