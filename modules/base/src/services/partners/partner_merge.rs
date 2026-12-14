use std::collections::BTreeMap;

use crisol_core::{CodeTerm, Domain, FieldKind, FieldValues, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ModelSchema, OrmError, SearchOptions};
use serde_json::json;
use sqlx::Row;

use crate::BaseModule;
use crate::models::{Partner, User};

pub struct PartnerMerge;

impl PartnerMerge {
    pub const TOO_FEW: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "Select at least two contacts to merge.",
        file!(),
    );
    pub const DESTINATION_OUTSIDE: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "The destination contact must be one of the contacts to merge.",
        file!(),
    );
    pub const WITH_USER: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "A contact linked to a user can only be the destination of a merge.",
        file!(),
    );
    pub const INTO_CHILD: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "A contact cannot be merged into one of its own child contacts.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 4] = [
        Self::TOO_FEW,
        Self::DESTINATION_OUTSIDE,
        Self::WITH_USER,
        Self::INTO_CHILD,
    ];
    const SKIPPED_FIELDS: [&'static str; 3] = ["active", "parent_path", "complete_name"];

    pub async fn merge(
        environment: &mut Environment,
        destination: i64,
        partner_ids: &[i64],
    ) -> Result<(), OrmError> {
        let sources: Vec<i64> = partner_ids
            .iter()
            .copied()
            .filter(|id| *id != destination)
            .collect();
        if sources.is_empty() {
            return Err(environment.user_error(Self::TOO_FEW));
        }
        if !partner_ids.contains(&destination) {
            return Err(environment.user_error(Self::DESTINATION_OUTSIDE));
        }
        environment
            .ensure_operation(Partner::NAME, &crisol_orm::Operation::Write, partner_ids)
            .await?;
        environment
            .as_superuser(async |environment| {
                Self::check(environment, destination, &sources).await?;
                Self::fill_destination(environment, destination, &sources).await?;
                for source in &sources {
                    Self::redirect(environment, destination, *source).await?;
                }
                environment
                    .browse(Partner::NAME, sources.clone())
                    .write(environment, FieldValues::new().with("active", false))
                    .await
            })
            .await
    }

    pub async fn reference_counts(
        environment: &mut Environment,
        partner_ids: &[i64],
    ) -> Result<BTreeMap<i64, i64>, OrmError> {
        let mut counts: BTreeMap<i64, i64> = partner_ids.iter().map(|id| (*id, 0)).collect();
        let registry = environment.registry().clone();
        for (schema, field) in Self::references(&registry) {
            let mut parameters = SqlParameters::new();
            let ids = parameters.push_ids(partner_ids);
            let column = SqlIdentifier::quote(&field)?;
            let sql = format!(
                "SELECT {column}, count(*) FROM {} WHERE {column} = ANY({ids}) GROUP BY {column}",
                SqlIdentifier::quote(schema.table())?
            );
            for row in environment
                .fetch_all(SqlStatement::new(sql, parameters))
                .await?
            {
                let partner: i64 = row.try_get(0)?;
                let count: i64 = row.try_get(1)?;
                *counts.entry(partner).or_default() += count;
            }
        }
        Ok(counts)
    }

    async fn check(
        environment: &mut Environment,
        destination: i64,
        sources: &[i64],
    ) -> Result<(), OrmError> {
        let users = environment
            .search_count(
                User::NAME,
                &Domain::is_in("partner_id", json!(sources)),
                &SearchOptions::new(),
            )
            .await?;
        if users > 0 {
            return Err(environment.user_error(Self::WITH_USER));
        }
        let mut current = Some(destination);
        let mut seen = Vec::new();
        while let Some(partner) = current.filter(|partner| !seen.contains(partner)) {
            seen.push(partner);
            let rows = environment
                .browse(Partner::NAME, vec![partner])
                .read(environment, &["parent_id"])
                .await?;
            current = rows
                .first()
                .and_then(|row| row.get("parent_id"))
                .and_then(Value::as_integer);
            if current.is_some_and(|parent| sources.contains(&parent)) {
                return Err(environment.user_error(Self::INTO_CHILD));
            }
        }
        Ok(())
    }

    async fn fill_destination(
        environment: &mut Environment,
        destination: i64,
        sources: &[i64],
    ) -> Result<(), OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(Partner::NAME)?;
        let fields: Vec<&str> = schema
            .fields()
            .iter()
            .filter(|field| {
                field.has_column()
                    && field.computation.is_none()
                    && field.related.is_none()
                    && !ModelSchema::is_magic(&field.name)
                    && !Self::SKIPPED_FIELDS.contains(&field.name.as_str())
                    && !matches!(
                        field.kind,
                        FieldKind::Binary | FieldKind::Image { .. } | FieldKind::Boolean
                    )
                    && field.name != "barcode"
            })
            .map(|field| field.name.as_str())
            .collect();
        let mut ids = vec![destination];
        ids.extend_from_slice(sources);
        let rows = environment
            .browse(Partner::NAME, ids)
            .read(environment, &fields)
            .await?;
        let Some(target) = rows
            .iter()
            .find(|row| row.get("id").and_then(Value::as_integer) == Some(destination))
        else {
            return Ok(());
        };
        let mut filled = FieldValues::new();
        for field in &fields {
            if *field == ModelSchema::ID || !Self::is_empty(target.get(field)) {
                continue;
            }
            let found = sources.iter().find_map(|source| {
                rows.iter()
                    .find(|row| row.get("id").and_then(Value::as_integer) == Some(*source))
                    .and_then(|row| row.get(field))
                    .filter(|value| !Self::is_empty(Some(value)))
                    .cloned()
            });
            if let Some(value) = found {
                filled.insert(field, value);
            }
        }
        if filled.is_empty() {
            return Ok(());
        }
        environment
            .browse(Partner::NAME, vec![destination])
            .write(environment, filled)
            .await
    }

    async fn redirect(
        environment: &mut Environment,
        destination: i64,
        source: i64,
    ) -> Result<(), OrmError> {
        let registry = environment.registry().clone();
        for (schema, field) in Self::references(&registry) {
            if schema.name() == Partner::NAME && field == ModelSchema::ID {
                continue;
            }
            Self::drop_conflicts(environment, schema, &field, None, destination, source).await?;
            let mut parameters = SqlParameters::new();
            let (to, from) = (
                parameters.push_integer(destination),
                parameters.push_integer(source),
            );
            let column = SqlIdentifier::quote(&field)?;
            let sql = format!(
                "UPDATE {} SET {column} = {to} WHERE {column} = {from}",
                SqlIdentifier::quote(schema.table())?
            );
            environment
                .execute(SqlStatement::new(sql, parameters))
                .await?;
        }
        for schema in registry.models().filter(|schema| !schema.is_abstract()) {
            for field in schema.fields() {
                match &field.kind {
                    FieldKind::Many2many {
                        comodel,
                        relation,
                        column,
                        comodel_column,
                    } if comodel == Partner::NAME => {
                        Self::redirect_relation(
                            environment,
                            relation,
                            column,
                            comodel_column,
                            destination,
                            source,
                        )
                        .await?;
                    }
                    _ => {}
                }
                if let Some(model_field) = field.model_field.as_deref()
                    && field.has_column()
                    && schema
                        .field(model_field)
                        .is_ok_and(|model| model.has_column())
                {
                    Self::drop_conflicts(
                        environment,
                        schema,
                        &field.name,
                        Some(model_field),
                        destination,
                        source,
                    )
                    .await?;
                    let mut parameters = SqlParameters::new();
                    let (to, from, model) = (
                        parameters.push_integer(destination),
                        parameters.push_integer(source),
                        parameters.push_text(Partner::NAME),
                    );
                    let sql = format!(
                        "UPDATE {} SET {} = {to} WHERE {} = {from} AND {} = {model}",
                        SqlIdentifier::quote(schema.table())?,
                        SqlIdentifier::quote(&field.name)?,
                        SqlIdentifier::quote(&field.name)?,
                        SqlIdentifier::quote(model_field)?
                    );
                    environment
                        .execute(SqlStatement::new(sql, parameters))
                        .await?;
                }
            }
        }
        Ok(())
    }

    async fn drop_conflicts(
        environment: &mut Environment,
        schema: &ModelSchema,
        field: &str,
        model_field: Option<&str>,
        destination: i64,
        source: i64,
    ) -> Result<(), OrmError> {
        for unique in schema
            .unique_constraints()
            .iter()
            .filter(|columns| columns.iter().any(|column| column == field))
        {
            let mut parameters = SqlParameters::new();
            let (to, from) = (
                parameters.push_integer(destination),
                parameters.push_integer(source),
            );
            let table = SqlIdentifier::quote(schema.table())?;
            let column = SqlIdentifier::quote(field)?;
            let mut same = Vec::new();
            for other in unique.iter().filter(|other| *other != field) {
                let other = SqlIdentifier::quote(other)?;
                same.push(format!("kept.{other} IS NOT DISTINCT FROM dropped.{other}"));
            }
            if let Some(model_field) = model_field {
                let model = parameters.push_text(Partner::NAME);
                same.push(format!(
                    "dropped.{} = {model}",
                    SqlIdentifier::quote(model_field)?
                ));
            }
            let condition = if same.is_empty() {
                String::new()
            } else {
                format!(" AND {}", same.join(" AND "))
            };
            let sql = format!(
                "DELETE FROM {table} dropped WHERE dropped.{column} = {from} AND EXISTS \
                 (SELECT 1 FROM {table} kept WHERE kept.{column} = {to}{condition})"
            );
            environment
                .execute(SqlStatement::new(sql, parameters))
                .await?;
        }
        Ok(())
    }

    async fn redirect_relation(
        environment: &mut Environment,
        relation: &str,
        column: &str,
        comodel_column: &str,
        destination: i64,
        source: i64,
    ) -> Result<(), OrmError> {
        let mut parameters = SqlParameters::new();
        let (to, from) = (
            parameters.push_integer(destination),
            parameters.push_integer(source),
        );
        let [table, owner, partner] = SqlIdentifier::quote_all([relation, column, comodel_column])?;
        let sql = format!(
            "WITH moved AS (DELETE FROM {table} WHERE {partner} = {from} RETURNING {owner}) \
             INSERT INTO {table} ({owner}, {partner}) SELECT DISTINCT {owner}, {to} FROM moved \
             ON CONFLICT DO NOTHING"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    fn references(registry: &crisol_orm::Registry) -> Vec<(&ModelSchema, String)> {
        registry
            .models()
            .filter(|schema| !schema.is_abstract())
            .flat_map(|schema| {
                schema
                    .fields()
                    .iter()
                    .filter(|field| {
                        field.has_column()
                            && matches!(&field.kind, FieldKind::Many2one { comodel, .. } if comodel == Partner::NAME)
                    })
                    .map(move |field| (schema, field.name.clone()))
            })
            .collect()
    }

    fn is_empty(value: Option<&Value>) -> bool {
        match value {
            None | Some(Value::Null | Value::Boolean(false)) => true,
            Some(Value::Text(text)) => text.trim().is_empty(),
            Some(Value::Ids(ids)) => ids.is_empty(),
            _ => false,
        }
    }
}
