use std::sync::Arc;

use crisol_core::{CrisolError, Domain, DomainOperator, FieldValues, Value};
use crisol_orm::sql::{SqlIdentifier, SqlStatement};
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_qweb::{CompiledTemplate, TemplateCompiler};
use crisol_views::{ViewDefinition, ViewResolver, XmlDocumentParser};
use serde_json::json;
use sqlx::Row;

use crate::services::{QwebTemplateCache, XmlReferences};

/// Finds QWeb templates by external identifier (`web.external_layout`) or
/// by view id (`t-call="{{ company.external_report_layout_id.id }}"`),
/// applies their active extensions in the requested language and compiles
/// them, once per change of the database's views (`QwebTemplateCache`).
pub struct QwebTemplateStore;

impl QwebTemplateStore {
    pub const VIEW_MODEL: &'static str = "ir.ui.view";

    pub async fn compiled(
        environment: &mut Environment,
        name: &str,
        language: &str,
    ) -> Result<Arc<CompiledTemplate>, OrmError> {
        let view_id = match name.parse::<i64>() {
            Ok(view_id) => view_id,
            Err(_) => XmlReferences::record_id(environment, name)
                .await
                .map_err(|_| {
                    CrisolError::Validation(format!("The template {name} does not exist."))
                })?,
        };
        let (database, stamp) = Self::stamp(environment).await?;
        let key = (database, view_id, language.to_owned());
        if let Some(template) = QwebTemplateCache::get(&key, &stamp) {
            return Ok(template);
        }
        let previous = environment.language().to_owned();
        environment.set_language(language);
        let compiled = environment
            .as_superuser(async |environment| Self::compile(environment, name, view_id).await)
            .await;
        environment.set_language(&previous);
        let template = Arc::new(compiled?);
        QwebTemplateCache::put(key, stamp, template.clone());
        Ok(template)
    }

    /// The database and a stamp of its views that changes with any of them.
    async fn stamp(environment: &mut Environment) -> Result<(String, String), OrmError> {
        let table = environment
            .registry()
            .model(Self::VIEW_MODEL)?
            .table
            .clone();
        let sql = format!(
            "SELECT current_database()::text, count(*)::text || ':' || coalesce(max(\"write_date\")::text, '') FROM {}",
            SqlIdentifier::quote(&table)?
        );
        let rows = environment
            .fetch_all(SqlStatement::without_parameters(sql))
            .await?;
        let row = rows
            .first()
            .ok_or_else(|| CrisolError::Validation("No views to read.".to_owned()))?;
        Ok((row.try_get(0)?, row.try_get(1)?))
    }

    async fn compile(
        environment: &mut Environment,
        name: &str,
        view_id: i64,
    ) -> Result<CompiledTemplate, OrmError> {
        let mut root = view_id;
        while let Some(parent) = Self::read(environment, &[root])
            .await?
            .first()
            .and_then(|view| view.get("inherit_id").and_then(Value::as_integer))
        {
            root = parent;
        }
        let mut views = Self::read(environment, &[root]).await?;
        let mut parents = vec![root];
        while !parents.is_empty() {
            let domain = Domain::condition("inherit_id", DomainOperator::In, json!(parents));
            let children = environment
                .search_read(
                    Self::VIEW_MODEL,
                    &domain,
                    &["inherit_id", "priority", "arch_db"],
                    &SearchOptions::new().order("id"),
                )
                .await?;
            parents = children
                .iter()
                .filter_map(|view| view.get("id").and_then(Value::as_integer))
                .collect();
            views.extend(children);
        }
        let mut definitions = Vec::with_capacity(views.len());
        for (load_order, view) in views.iter().enumerate() {
            let arch = view
                .get("arch_db")
                .and_then(Value::as_text)
                .unwrap_or_default();
            definitions.push(ViewDefinition {
                xml_id: Self::integer(view, "id").to_string(),
                model: String::new(),
                inherit_id: view
                    .get("inherit_id")
                    .and_then(Value::as_integer)
                    .map(|parent| parent.to_string()),
                priority: Self::integer(view, "priority") as i32,
                load_order,
                arch: XmlDocumentParser::parse_keeping_whitespace(arch)
                    .map_err(|error| Self::invalid(name, &error.to_string()))?,
            });
        }
        let resolved = ViewResolver::new(definitions)
            .resolve(&root.to_string())
            .map_err(|error| Self::invalid(name, &error.to_string()))?;
        TemplateCompiler::compile(name, &resolved)
            .map_err(|error| Self::invalid(name, &error.to_string()))
    }

    async fn read(
        environment: &mut Environment,
        ids: &[i64],
    ) -> Result<Vec<FieldValues>, OrmError> {
        environment
            .browse(Self::VIEW_MODEL, ids.to_vec())
            .read(environment, &["inherit_id", "priority", "arch_db"])
            .await
    }

    fn integer(view: &FieldValues, field: &str) -> i64 {
        view.get(field)
            .and_then(Value::as_integer)
            .unwrap_or_default()
    }

    fn invalid(name: &str, reason: &str) -> OrmError {
        CrisolError::Validation(format!("The template {name} is invalid: {reason}")).into()
    }
}
