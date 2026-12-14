use std::collections::BTreeMap;

use crisol_core::{
    CrisolError, DateGranularity, Domain, FieldDefinition, FieldKind, GroupBy, Value,
};
use sqlx::Row;

use crate::records::{GroupCombination, GroupRow, HierarchyResolver, SearchExecutor};
use crate::sql::{
    RowDecoder, SqlIdentifier, SqlParameters, SqlStatement, TableAlias, TranslatedText,
};
use crate::{Environment, OrmError};

pub(crate) struct GroupExecutor;

impl GroupExecutor {
    pub(crate) async fn read_group(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
        group_by: &GroupBy,
        aggregates: &[&str],
    ) -> Result<Vec<GroupRow>, OrmError> {
        let combinations = Self::read_combinations(
            environment,
            model,
            domain,
            std::slice::from_ref(group_by),
            aggregates,
        )
        .await?;
        Ok(combinations
            .into_iter()
            .map(|combination| GroupRow {
                value: combination.values.into_iter().next().unwrap_or(Value::Null),
                count: combination.count,
                sums: combination.sums,
            })
            .collect())
    }

    pub(crate) async fn read_combinations(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
        group_bys: &[GroupBy],
        aggregates: &[&str],
    ) -> Result<Vec<GroupCombination>, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut used_fields: Vec<&str> = group_bys
            .iter()
            .map(|group_by| group_by.field_name.as_str())
            .collect();
        used_fields.extend_from_slice(aggregates);
        let access = SearchExecutor::read_access(environment, model, domain, None).await?;
        if let Some(field_access) = environment.field_access(model).await? {
            field_access.ensure_visible(&used_fields)?;
        }
        let mut parameters = SqlParameters::new();
        let mut grouped = Vec::with_capacity(group_bys.len());
        for group_by in group_bys {
            let field_name = group_by.field_name.as_str();
            let field = schema.field(field_name)?;
            if !field.has_column() {
                return Err(
                    CrisolError::InvalidGroupBy(format!("`{field_name}` has no column")).into(),
                );
            }
            let granularity = group_by.granularity_for(&field.kind)?;
            let mut column = SqlIdentifier::qualified(TableAlias::SEARCH, field_name)?;
            if field.translation.is_translated() {
                column = TranslatedText::expression(
                    &column,
                    environment.context().language(),
                    &mut parameters,
                );
            }
            grouped.push((
                field,
                granularity,
                Self::group_expression(field, &column, granularity)?,
            ));
        }
        let sums: Vec<&FieldDefinition> = aggregates
            .iter()
            .map(|name| schema.field(name))
            .collect::<Result<_, _>>()?;
        let mut selected: Vec<String> = grouped
            .iter()
            .enumerate()
            .map(|(position, (_, _, expression))| format!("{expression} AS group_value_{position}"))
            .collect();
        selected.push("count(*)".to_owned());
        for sum_field in &sums {
            selected.push(Self::sum_expression(sum_field)?);
        }
        let domain = &HierarchyResolver::resolve(environment, model, domain).await?;
        let condition =
            SearchExecutor::condition(environment, model, domain, false, &access, &mut parameters)?;
        let positions: Vec<String> = (1..=grouped.len())
            .map(|position| position.to_string())
            .collect();
        let grouping = if positions.is_empty() {
            String::new()
        } else {
            let ordering: Vec<String> = positions
                .iter()
                .map(|position| format!("{position} NULLS LAST"))
                .collect();
            format!(
                " GROUP BY {} ORDER BY {}",
                positions.join(", "),
                ordering.join(", ")
            )
        };
        let sql = format!(
            "SELECT {} FROM {} {} WHERE {condition}{grouping}",
            selected.join(", "),
            SqlIdentifier::quote(&schema.table)?,
            TableAlias::SEARCH
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let count_position = grouped.len();
        let mut combinations = Vec::with_capacity(rows.len());
        for row in &rows {
            let mut values = Vec::with_capacity(grouped.len());
            for (position, (field, granularity, _)) in grouped.iter().enumerate() {
                values.push(match granularity {
                    Some(_) => row
                        .try_get::<Option<String>, _>(position)?
                        .map(Value::Text)
                        .unwrap_or(Value::Null),
                    None => RowDecoder::decode(row, position, &field.kind)?,
                });
            }
            let mut totals = BTreeMap::new();
            for (position, sum_field) in sums.iter().enumerate() {
                totals.insert(
                    sum_field.name.clone(),
                    RowDecoder::decode(row, count_position + 1 + position, &sum_field.kind)?,
                );
            }
            combinations.push(GroupCombination {
                values,
                count: row.try_get(count_position)?,
                sums: totals,
            });
        }
        Ok(combinations)
    }

    fn group_expression(
        field: &FieldDefinition,
        column: &str,
        granularity: Option<DateGranularity>,
    ) -> Result<String, CrisolError> {
        match (&field.kind, granularity) {
            (FieldKind::Date | FieldKind::DateTime, Some(granularity)) => {
                let pattern = match granularity {
                    DateGranularity::Day => "YYYY-MM-DD",
                    DateGranularity::Month => "YYYY-MM",
                    DateGranularity::Year => "YYYY",
                };
                Ok(format!("to_char({column}, '{pattern}')"))
            }
            (
                FieldKind::Char
                | FieldKind::Text
                | FieldKind::Selection(_)
                | FieldKind::Boolean
                | FieldKind::Integer
                | FieldKind::Many2one { .. },
                None,
            ) => Ok(column.to_owned()),
            _ => Err(CrisolError::InvalidGroupBy(format!(
                "records cannot be grouped by `{}`",
                field.name
            ))),
        }
    }

    fn sum_expression(field: &FieldDefinition) -> Result<String, CrisolError> {
        let column = SqlIdentifier::qualified(TableAlias::SEARCH, &field.name)?;
        match field.kind {
            FieldKind::Integer => Ok(format!("COALESCE(sum({column}), 0)::bigint")),
            FieldKind::Float => Ok(format!("COALESCE(sum({column}), 0)::double precision")),
            FieldKind::Monetary => Ok(format!("COALESCE(sum({column}), 0)::numeric")),
            _ => Err(CrisolError::InvalidGroupBy(format!(
                "`{}` cannot be summed",
                field.name
            ))),
        }
    }
}
