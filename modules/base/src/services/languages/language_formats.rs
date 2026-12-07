use chrono::{NaiveDate, NaiveDateTime};
use crisol_core::{Domain, DomainOperator, ServerDateFormat, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use rust_decimal::Decimal;
use serde_json::json;

/// How a language writes numbers, dates and times (`res.lang`), for
/// printed documents and emails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageFormats {
    pub date_format: String,
    pub time_format: String,
    pub decimal_point: String,
    pub thousands_separator: String,
    /// Sizes of the digit groups from the right; a final 0 repeats the last one.
    pub grouping: Vec<i64>,
}

impl LanguageFormats {
    pub const LANGUAGE_MODEL: &'static str = "res.lang";

    /// The formats of a language code (`es_PE`); English's when it is unknown.
    pub async fn load(environment: &mut Environment, code: &str) -> Result<Self, OrmError> {
        let domain = Domain::condition("code", DomainOperator::Equal, json!(code));
        let rows = environment
            .as_superuser(async |environment| {
                let active_test = environment.active_test();
                environment.set_active_test(false);
                let rows = environment
                    .search_read(
                        Self::LANGUAGE_MODEL,
                        &domain,
                        &[
                            "date_format",
                            "time_format",
                            "decimal_point",
                            "thousands_sep",
                            "grouping",
                        ],
                        &SearchOptions::new().limit(1),
                    )
                    .await;
                environment.set_active_test(active_test);
                rows
            })
            .await;
        let Some(row) = rows?.into_iter().next() else {
            return Ok(Self::default());
        };
        let text = |field: &str, default: &str| {
            row.get(field)
                .and_then(Value::as_text)
                .unwrap_or(default)
                .to_owned()
        };
        Ok(Self {
            date_format: text("date_format", ServerDateFormat::LANGUAGE_DATE),
            time_format: text("time_format", ServerDateFormat::LANGUAGE_TIME),
            decimal_point: text("decimal_point", "."),
            thousands_separator: text("thousands_sep", ""),
            grouping: Self::parse_grouping(&text("grouping", "[]")),
        })
    }

    pub fn integer(&self, value: i64) -> String {
        self.number(&value.to_string())
    }

    pub fn decimal(&self, value: Decimal, digits: u32) -> String {
        self.number(&format!("{:.*}", digits as usize, value.round_dp(digits)))
    }

    pub fn float(&self, value: f64, digits: usize) -> String {
        self.number(&format!("{value:.digits$}"))
    }

    pub fn date(&self, date: NaiveDate) -> String {
        date.format(&self.date_format).to_string()
    }

    pub fn datetime(&self, moment: NaiveDateTime) -> String {
        format!(
            "{} {}",
            moment.format(&self.date_format),
            moment.format(&self.time_format)
        )
    }

    /// `-1234567.50` with the language's separators: `-1,234,567.50`.
    fn number(&self, plain: &str) -> String {
        let (sign, digits) = match plain.strip_prefix('-') {
            Some(rest) => ("-", rest),
            None => ("", plain),
        };
        let (integer, fraction) = match digits.split_once('.') {
            Some((integer, fraction)) => (integer, Some(fraction)),
            None => (digits, None),
        };
        let mut text = format!("{sign}{}", self.group(integer));
        if let Some(fraction) = fraction {
            text.push_str(&self.decimal_point);
            text.push_str(fraction);
        }
        text
    }

    fn group(&self, integer: &str) -> String {
        if self.thousands_separator.is_empty() || self.grouping.is_empty() {
            return integer.to_owned();
        }
        let digits: Vec<char> = integer.chars().collect();
        let mut groups: Vec<String> = Vec::new();
        let mut end = digits.len();
        let mut size = 0;
        let mut sizes = self.grouping.iter();
        while end > 0 {
            match sizes.next() {
                Some(0) => {}
                Some(next) if *next > 0 => size = *next as usize,
                Some(_) => size = end,
                None if self.grouping.last() == Some(&0) => {}
                None => size = end,
            }
            let start = end.saturating_sub(size.max(1));
            groups.push(digits[start..end].iter().collect());
            end = start;
        }
        groups.reverse();
        groups.join(&self.thousands_separator)
    }

    /// `[3,0]` as `[3, 0]`.
    fn parse_grouping(text: &str) -> Vec<i64> {
        text.trim_matches(|character| character == '[' || character == ']')
            .split(',')
            .filter_map(|size| size.trim().parse().ok())
            .collect()
    }
}

impl Default for LanguageFormats {
    /// English (`en_US`).
    fn default() -> Self {
        Self {
            date_format: ServerDateFormat::LANGUAGE_DATE.to_owned(),
            time_format: ServerDateFormat::LANGUAGE_TIME.to_owned(),
            decimal_point: ".".to_owned(),
            thousands_separator: ",".to_owned(),
            grouping: vec![3, 0],
        }
    }
}
