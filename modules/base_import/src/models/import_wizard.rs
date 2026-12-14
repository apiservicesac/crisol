use crisol_core::Value;
use crisol_macros::{methods, model};
use crisol_orm::{Attachment, Environment, Operation, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::services::{ImportExecutor, ImportFields, ImportFile, ImportOptions};

#[model(name = "base_import.import", description = "Base Import", transient)]
pub struct ImportWizard {
    pub id: i64,
    #[field(string = "Model", required)]
    pub res_model: String,
}

#[methods]
impl ImportWizard {
    pub const PREVIEW_ROWS: usize = 10;

    #[api(
        read,
        description = "Read an uploaded file: headers, the first rows and the fields they match"
    )]
    async fn parse_preview(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let (model, rows, options) = Self::read_file(environment, &arguments).await?;
        let registry = environment.registry().clone();
        let schema = registry.model(&model)?;
        let headers: Vec<String> = if options.has_headers {
            rows.first().cloned().unwrap_or_default()
        } else {
            Vec::new()
        };
        let width = rows.iter().map(Vec::len).max().unwrap_or_default();
        let matches: Vec<Json> = (0..width)
            .map(|column| {
                headers
                    .get(column)
                    .and_then(|header| ImportFields::matched(schema, header))
                    .map_or(Json::Null, Json::String)
            })
            .collect();
        let body = &rows[usize::from(options.has_headers).min(rows.len())..];
        Ok(json!({
            "headers": headers,
            "matches": matches,
            "preview": body.iter().take(Self::PREVIEW_ROWS).collect::<Vec<_>>(),
            "row_count": body.len(),
            "fields": ImportFields::importable(schema).iter().map(|field| field.name.clone()).collect::<Vec<_>>(),
        }))
    }

    #[api(
        write,
        description = "Import (or only test) the uploaded file with the chosen column fields"
    )]
    async fn execute_import(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let (model, rows, options) = Self::read_file(environment, &arguments).await?;
        let columns: Vec<Option<String>> = arguments
            .get("fields")
            .and_then(Json::as_array)
            .map(|fields| {
                fields
                    .iter()
                    .map(|field| field.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        let dry_run = arguments
            .get("dryrun")
            .and_then(Json::as_bool)
            .unwrap_or(false);
        let start = usize::from(options.has_headers).min(rows.len());
        let outcome = ImportExecutor::run(
            environment,
            &model,
            &columns,
            &rows[start..],
            start + 1,
            dry_run,
        )
        .await?;
        if !dry_run
            && outcome.errors.is_empty()
            && let Some(attachment_id) = arguments.get("attachment_id").and_then(Json::as_i64)
        {
            environment
                .browse(Attachment::NAME, vec![attachment_id])
                .unlink(environment)
                .await?;
        }
        Ok(json!({
            "ids": outcome.ids,
            "messages": outcome.errors.iter().map(|error| error.to_json()).collect::<Vec<_>>(),
        }))
    }

    async fn read_file(
        environment: &mut Environment,
        arguments: &Json,
    ) -> Result<(String, Vec<Vec<String>>, ImportOptions), OrmError> {
        let model = arguments
            .get("res_model")
            .and_then(Json::as_str)
            .unwrap_or_default()
            .to_owned();
        environment
            .ensure_operation(&model, &Operation::Import, &[])
            .await?;
        let attachment_id = arguments
            .get("attachment_id")
            .and_then(Json::as_i64)
            .unwrap_or_default();
        let attachment = environment
            .browse(Attachment::NAME, vec![attachment_id])
            .read(environment, &["name", "checksum"])
            .await?;
        let row = attachment
            .first()
            .ok_or_else(|| environment.user_error(ImportFile::UNREADABLE))?;
        let name = row
            .get("name")
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned();
        let checksum = row
            .get("checksum")
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned();
        let store = environment
            .services()
            .attachment_store
            .clone()
            .ok_or_else(|| environment.user_error(ImportFile::UNREADABLE))?;
        let content = store.load(&checksum).await?;
        let options = ImportOptions::from_json(arguments.get("options"));
        let parsing = options.clone();
        let rows = tokio::task::spawn_blocking(move || ImportFile::rows(&content, &name, &parsing))
            .await
            .map_err(|_| environment.user_error(ImportFile::UNREADABLE))?
            .map_err(|term| environment.user_error(term))?;
        Ok((model, rows, options))
    }
}
