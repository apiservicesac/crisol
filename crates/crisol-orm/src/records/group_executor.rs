use std::collections::BTreeMap;

use crisol_core::{CrisolError, Domain, FieldDefinition, FieldKind, Value};
use sqlx::Row;

use super::{DateGranularity, GroupRow, HierarchyResolver, SearchExecutor};
use crate::sql::{RowDecoder, SqlIdentifier, SqlParameters, SqlStatement, TranslatedText};
use crate::{Environment, OrmError};

/// Groups records by one field in a single `GROUP BY`, with record counts
/// and sums, under the same archived and company rules as a search.
pub(crate) struct GroupExecutor;

impl GroupExecutor {
    pub(crate) async fn read_group(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
        group_by: &str,
        aggregates: &[&str],
    ) -> Result<Vec<GroupRow>, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let (field_name, granularity) = match group_by.split_once(':') {
            Some((field_name, granularity)) => {
                (field_name, Some(DateGranularity::parse(granularity)?))
            }
            None => (group_by, None),
        };
        let mut used_fields = vec![field_name];
        used_fields.extend_from_slice(aggregates);
        let access = SearchExecutor::read_access(environment, model, domain, None).await?;
        if let Some(field_access) = environment.field_access(model).await? {
            field_access.ensure_visible(&used_fields)?;
        }
        let field = schema.field(field_name)?;
        if !field.has_column() {
            return Err(CrisolError::InvalidDomain(format!(
                "cannot group by `{field_name}`, it has no column"
            ))
            .into());
        }
        let mut parameters = SqlParameters::new();
        let mut column = SqlIdentifier::qualified(SearchExecutor::ALIAS, field_name)?;
        if field.translation.is_translated() {
            column = TranslatedText::expression(
                &column,
                environment.context().language(),
                &mut parameters,
            );
        }
        let group_expression = Self::group_expression(field, &column, granularity)?;
        let sums: Vec<&FieldDefinition> = aggregates
            .iter()
            .map(|name| schema.field(name))
            .collect::<Result<_, _>>()?;
        let mut selected = vec![
            format!("{group_expression} AS group_value"),
            "count(*)".to_owned(),
        ];
        for sum_field in &sums {
            selected.push(Self::sum_expression(sum_field)?);
        }
        let domain = &HierarchyResolver::resolve(environment, model, domain).await?;
        let condition =
            SearchExecutor::condition(environment, model, domain, false, &access, &mut parameters)?;
        let sql = format!(
            "SELECT {} FROM {} {} WHERE {condition} GROUP BY 1 ORDER BY 1 NULLS LAST",
            selected.join(", "),
            SqlIdentifier::quote(&schema.table)?,
            SearchExecutor::ALIAS
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut groups = Vec::with_capacity(rows.len());
        for row in &rows {
            let value = match granularity {
                Some(_) => row
                    .try_get::<Option<String>, _>(0)?
                    .map(Value::Text)
                    .unwrap_or(Value::Null),
                None => RowDecoder::decode(row, 0, &field.kind)?,
            };
            let mut totals = BTreeMap::new();
            for (position, sum_field) in sums.iter().enumerate() {
                totals.insert(
                    sum_field.name.clone(),
                    RowDecoder::decode(row, position + 2, &sum_field.kind)?,
                );
            }
            groups.push(GroupRow {
                value,
                count: row.try_get(1)?,
                sums: totals,
            });
        }
        Ok(groups)
    }

    fn group_expression(
        field: &FieldDefinition,
        column: &str,
        granularity: Option<DateGranularity>,
    ) -> Result<String, CrisolError> {
        match (&field.kind, granularity) {
            (FieldKind::Date | FieldKind::DateTime, Some(granularity)) => {
                Ok(format!("to_char({column}, '{}')", granularity.pattern()))
            }
            (FieldKind::Date | FieldKind::DateTime, None) => Ok(format!(
                "to_char({column}, '{}')",
                DateGranularity::Month.pattern()
            )),
            (
                FieldKind::Char
                | FieldKind::Text
                | FieldKind::Selection(_)
                | FieldKind::Boolean
                | FieldKind::Integer
                | FieldKind::Many2one { .. },
                None,
            ) => Ok(column.to_owned()),
            _ => Err(CrisolError::InvalidDomain(format!(
                "cannot group by `{}`",
                field.name
            ))),
        }
    }

    fn sum_expression(field: &FieldDefinition) -> Result<String, CrisolError> {
        let column = SqlIdentifier::qualified(SearchExecutor::ALIAS, &field.name)?;
        match field.kind {
            FieldKind::Integer => Ok(format!("COALESCE(sum({column}), 0)::bigint")),
            FieldKind::Float => Ok(format!("COALESCE(sum({column}), 0)::double precision")),
            FieldKind::Monetary => Ok(format!("COALESCE(sum({column}), 0)::numeric")),
            _ => Err(CrisolError::InvalidDomain(format!(
                "cannot sum `{}`",
                field.name
            ))),
        }
    }
}
