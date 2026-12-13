use chrono::{Datelike, Days, NaiveDate, Utc};
use crisol_core::{CrisolError, FieldKind, FieldValues, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ModelSchema, OrmError};
use sqlx::Row;

use crate::models::{Sequence, SequenceDateRange};
use crate::services::{SequenceAffix, SequenceSettings};

// Locks the sequence row until commit: call it on confirmation, never for drafts.
pub struct SequenceNumber;

impl SequenceNumber {
    pub async fn next(environment: &mut Environment, code: &str) -> Result<String, OrmError> {
        Self::next_by_code(environment, code, None).await
    }

    pub async fn next_by_code(
        environment: &mut Environment,
        code: &str,
        date: Option<NaiveDate>,
    ) -> Result<String, OrmError> {
        let mut parameters = SqlParameters::new();
        let code_parameter = parameters.push_value(&FieldKind::Char, &code.into())?;
        let companies = match environment.context().company_id() {
            Some(company) => vec![company],
            None => environment.context().company_ids().to_vec(),
        };
        let companies = parameters.push_ids(&companies);
        let [table, id_column, code_column, active_column, company_column] =
            SqlIdentifier::quote_all([
                Sequence::TABLE,
                ModelSchema::ID,
                Sequence::FIELD_CODE,
                Sequence::FIELD_ACTIVE,
                Sequence::FIELD_COMPANY_ID,
            ])?;
        let sql = format!(
            "SELECT {id_column} FROM {table} WHERE {code_column} = {code_parameter} \
             AND {active_column} AND ({company_column} IS NULL \
             OR {company_column} = ANY({companies})) \
             ORDER BY {company_column} NULLS LAST, {id_column} LIMIT 1"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let id: i64 = rows
            .first()
            .ok_or_else(|| OrmError::missing(format!("no sequence with code `{code}`")))?
            .try_get(0)?;
        Self::next_by_id(environment, id, date).await
    }

    pub async fn next_by_id(
        environment: &mut Environment,
        id: i64,
        date: Option<NaiveDate>,
    ) -> Result<String, OrmError> {
        let settings = Self::settings(environment, id).await?;
        let (number, range_start) = if settings.use_date_range {
            let day = date.unwrap_or_else(|| Utc::now().date_naive());
            let (range, range_start) = Self::date_range(environment, id, day).await?;
            let number = Self::increment(
                environment,
                SequenceDateRange::TABLE,
                range,
                settings.number_increment,
            )
            .await?;
            (number, Some(range_start))
        } else {
            let number =
                Self::increment(environment, Sequence::TABLE, id, settings.number_increment)
                    .await?;
            (number, None)
        };
        let affix = SequenceAffix::new(Utc::now(), date, range_start);
        let invalid = || {
            OrmError::Core(CrisolError::Validation(
                Sequence::INVALID_AFFIX.source.to_owned(),
            ))
        };
        let prefix = affix
            .fill(settings.prefix.as_deref().unwrap_or_default())
            .ok_or_else(invalid)?;
        let suffix = affix
            .fill(settings.suffix.as_deref().unwrap_or_default())
            .ok_or_else(invalid)?;
        let width = usize::try_from(settings.padding).unwrap_or_default();
        Ok(format!("{prefix}{number:0width$}{suffix}"))
    }

    async fn settings(
        environment: &mut Environment,
        id: i64,
    ) -> Result<SequenceSettings, OrmError> {
        let mut parameters = SqlParameters::new();
        let id_parameter = parameters.push_value(&FieldKind::Integer, &Value::Integer(id))?;
        let [
            table,
            id_column,
            prefix,
            suffix,
            padding,
            increment,
            use_date_range,
        ] = SqlIdentifier::quote_all([
            Sequence::TABLE,
            ModelSchema::ID,
            Sequence::FIELD_PREFIX,
            Sequence::FIELD_SUFFIX,
            Sequence::FIELD_PADDING,
            Sequence::FIELD_NUMBER_INCREMENT,
            Sequence::FIELD_USE_DATE_RANGE,
        ])?;
        let sql = format!(
            "SELECT {prefix}, {suffix}, {padding}, {increment}, {use_date_range} \
             FROM {table} WHERE {id_column} = {id_parameter}"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let row = rows
            .first()
            .ok_or_else(|| OrmError::missing(format!("no sequence with id {id}")))?;
        Ok(SequenceSettings {
            prefix: row.try_get(0)?,
            suffix: row.try_get(1)?,
            padding: row.try_get(2)?,
            number_increment: row.try_get(3)?,
            use_date_range: row.try_get::<Option<bool>, _>(4)?.unwrap_or_default(),
        })
    }

    async fn increment(
        environment: &mut Environment,
        table: &str,
        id: i64,
        step: i64,
    ) -> Result<i64, OrmError> {
        let mut parameters = SqlParameters::new();
        let step_parameter = parameters.push_value(&FieldKind::Integer, &Value::Integer(step))?;
        let id_parameter = parameters.push_value(&FieldKind::Integer, &Value::Integer(id))?;
        let [quoted_table, id_column, next_column] =
            SqlIdentifier::quote_all([table, ModelSchema::ID, Sequence::FIELD_NUMBER_NEXT])?;
        let sql = format!(
            "UPDATE {quoted_table} SET {next_column} = {next_column} + {step_parameter} \
             WHERE {id_column} = {id_parameter} RETURNING {next_column} - {step_parameter}"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        Ok(rows
            .first()
            .ok_or_else(|| OrmError::missing(format!("no row {id} in {table}")))?
            .try_get(0)?)
    }

    async fn date_range(
        environment: &mut Environment,
        sequence_id: i64,
        day: NaiveDate,
    ) -> Result<(i64, NaiveDate), OrmError> {
        let mut parameters = SqlParameters::new();
        let sequence = parameters.push_value(&FieldKind::Integer, &Value::Integer(sequence_id))?;
        let day_parameter = parameters.push_value(&FieldKind::Date, &Value::Date(day))?;
        let year_start = NaiveDate::from_ymd_opt(day.year(), 1, 1).unwrap_or(day);
        let year_end = NaiveDate::from_ymd_opt(day.year(), 12, 31).unwrap_or(day);
        let start_parameter = parameters.push_value(&FieldKind::Date, &Value::Date(year_start))?;
        let end_parameter = parameters.push_value(&FieldKind::Date, &Value::Date(year_end))?;
        let [table, id_column, sequence_column, from_column, to_column] =
            SqlIdentifier::quote_all([
                SequenceDateRange::TABLE,
                ModelSchema::ID,
                SequenceDateRange::FIELD_SEQUENCE_ID,
                SequenceDateRange::FIELD_DATE_FROM,
                SequenceDateRange::FIELD_DATE_TO,
            ])?;
        let sql = format!(
            "SELECT current_range.{id_column}, current_range.{from_column}, \
               (SELECT max({to_column}) FROM {table} WHERE {sequence_column} = {sequence} \
                  AND {to_column} >= {start_parameter} AND {to_column} < {day_parameter}), \
               (SELECT min({from_column}) FROM {table} WHERE {sequence_column} = {sequence} \
                  AND {from_column} > {day_parameter} AND {from_column} <= {end_parameter}) \
             FROM (SELECT 1) AS anchor LEFT JOIN LATERAL \
               (SELECT {id_column}, {from_column} FROM {table} WHERE {sequence_column} = {sequence} \
                  AND {from_column} <= {day_parameter} AND {to_column} >= {day_parameter} LIMIT 1) \
               AS current_range ON true"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let row = rows
            .first()
            .ok_or_else(|| OrmError::missing("no date range"))?;
        if let (Some(id), Some(start)) = (
            row.try_get::<Option<i64>, _>(0)?,
            row.try_get::<Option<NaiveDate>, _>(1)?,
        ) {
            return Ok((id, start));
        }
        let previous_end: Option<NaiveDate> = row.try_get(2)?;
        let next_start: Option<NaiveDate> = row.try_get(3)?;
        let date_from = previous_end
            .and_then(|end| end.checked_add_days(Days::new(1)))
            .unwrap_or(year_start);
        let date_to = next_start
            .and_then(|start| start.checked_sub_days(Days::new(1)))
            .unwrap_or(year_end);
        let range = Self::create_range(environment, sequence_id, date_from, date_to).await?;
        Ok((range, date_from))
    }

    async fn create_range(
        environment: &mut Environment,
        sequence_id: i64,
        date_from: NaiveDate,
        date_to: NaiveDate,
    ) -> Result<i64, OrmError> {
        let created = environment
            .as_superuser(async |environment| {
                environment
                    .create(
                        SequenceDateRange::NAME,
                        vec![
                            FieldValues::new()
                                .with(SequenceDateRange::FIELD_SEQUENCE_ID, sequence_id)
                                .with(SequenceDateRange::FIELD_DATE_FROM, Value::Date(date_from))
                                .with(SequenceDateRange::FIELD_DATE_TO, Value::Date(date_to)),
                        ],
                    )
                    .await
            })
            .await;
        Ok(created?.ids()[0])
    }
}
