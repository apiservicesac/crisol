use chrono::{Datelike, Days, NaiveDate, Utc};
use crisol_core::{CrisolError, FieldKind, FieldValues, Value};
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError};
use sqlx::Row;

use crate::models::Sequence;
use crate::services::{SequenceAffix, SequenceSettings};

/// Takes the next number of an `ir.sequence` with one UPDATE that locks the
/// sequence row (or its date range's row) only until the transaction ends,
/// so numbers never repeat nor skip. Call it when a document is confirmed,
/// never for drafts, so the lock stays short.
pub struct SequenceNumber;

impl SequenceNumber {
    pub const DATE_RANGE_MODEL: &'static str = "ir.sequence.date_range";

    /// The next number of the sequence with this code: the current company's
    /// one first, then a shared one (Odoo's `next_by_code`).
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
        let companies = match environment.company_id() {
            Some(company) => vec![company],
            None => environment.company_ids().to_vec(),
        };
        let companies = parameters.push_ids(&companies);
        let sql = format!(
            "SELECT id FROM ir_sequence WHERE code = {code_parameter} AND active \
             AND (company_id IS NULL OR company_id = ANY({companies})) \
             ORDER BY company_id NULLS LAST, id LIMIT 1"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let id: i64 = rows
            .first()
            .ok_or_else(|| {
                OrmError::Core(CrisolError::Validation(format!(
                    "no sequence with code `{code}`"
                )))
            })?
            .try_get(0)?;
        Self::next_by_id(environment, id, date).await
    }

    /// The next number of a sequence; `date` (today when empty) picks the
    /// date range and fills the date placeholders.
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
                "ir_sequence_date_range",
                range,
                settings.number_increment,
            )
            .await?;
            (number, Some(range_start))
        } else {
            let number =
                Self::increment(environment, "ir_sequence", id, settings.number_increment).await?;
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
        let sql = format!(
            "SELECT prefix, suffix, padding, number_increment, use_date_range \
             FROM ir_sequence WHERE id = {id_parameter}"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let row = rows.first().ok_or_else(|| {
            OrmError::Core(CrisolError::Validation(format!("no sequence with id {id}")))
        })?;
        Ok(SequenceSettings {
            prefix: row.try_get(0)?,
            suffix: row.try_get(1)?,
            padding: row.try_get(2)?,
            number_increment: row.try_get(3)?,
            use_date_range: row.try_get::<Option<bool>, _>(4)?.unwrap_or_default(),
        })
    }

    /// Adds the step to `number_next` and returns the number taken, locking
    /// the row until the transaction ends.
    async fn increment(
        environment: &mut Environment,
        table: &str,
        id: i64,
        step: i64,
    ) -> Result<i64, OrmError> {
        let mut parameters = SqlParameters::new();
        let step_parameter = parameters.push_value(&FieldKind::Integer, &Value::Integer(step))?;
        let id_parameter = parameters.push_value(&FieldKind::Integer, &Value::Integer(id))?;
        let sql = format!(
            "UPDATE {} SET number_next = number_next + {step_parameter} \
             WHERE id = {id_parameter} RETURNING number_next - {step_parameter}",
            crisol_orm::sql::SqlIdentifier::quote(table)?
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        Ok(rows
            .first()
            .ok_or_else(|| {
                OrmError::Core(CrisolError::Validation(format!("no row {id} in {table}")))
            })?
            .try_get(0)?)
    }

    /// The date range of the sequence holding `day`, created when missing:
    /// the calendar year of `day`, shortened so it does not overlap the
    /// existing ranges (Odoo's `_create_date_range_seq`).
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
        let sql = format!(
            "SELECT \
               (SELECT id FROM ir_sequence_date_range WHERE sequence_id = {sequence} \
                  AND date_from <= {day_parameter} AND date_to >= {day_parameter} LIMIT 1), \
               (SELECT date_from FROM ir_sequence_date_range WHERE sequence_id = {sequence} \
                  AND date_from <= {day_parameter} AND date_to >= {day_parameter} LIMIT 1), \
               (SELECT max(date_to) FROM ir_sequence_date_range WHERE sequence_id = {sequence} \
                  AND date_to >= {start_parameter} AND date_to < {day_parameter}), \
               (SELECT min(date_from) FROM ir_sequence_date_range WHERE sequence_id = {sequence} \
                  AND date_from > {day_parameter} AND date_from <= {end_parameter})"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let row = rows
            .first()
            .ok_or_else(|| OrmError::Core(CrisolError::Validation("no date range".to_owned())))?;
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
        let created = environment
            .as_superuser(async |environment| {
                environment
                    .create(
                        Self::DATE_RANGE_MODEL,
                        vec![
                            FieldValues::new()
                                .with("sequence_id", sequence_id)
                                .with("date_from", Value::Date(date_from))
                                .with("date_to", Value::Date(date_to)),
                        ],
                    )
                    .await
            })
            .await;
        Ok((created?.ids()[0], date_from))
    }
}
