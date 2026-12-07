use crate::{HtmlEscaper, QwebValue};

/// Python's `str()` and `repr()` of values, and the HTML `t-out` writes.
pub struct ValueDisplay;

impl ValueDisplay {
    pub const DATE_FORMAT: &'static str = "%Y-%m-%d";
    pub const DATETIME_FORMAT: &'static str = "%Y-%m-%d %H:%M:%S";

    /// `str(value)`.
    pub fn text(value: &QwebValue) -> String {
        match value {
            QwebValue::None => "None".to_owned(),
            QwebValue::Boolean(true) => "True".to_owned(),
            QwebValue::Boolean(false) => "False".to_owned(),
            QwebValue::Integer(number) => number.to_string(),
            QwebValue::Float(number) => Self::float(*number),
            QwebValue::Decimal(number) => number.to_string(),
            QwebValue::Text(text) | QwebValue::Markup(text) => text.to_string(),
            QwebValue::Date(date) => date.format(Self::DATE_FORMAT).to_string(),
            QwebValue::DateTime(moment) => moment.format(Self::DATETIME_FORMAT).to_string(),
            QwebValue::List(items) => format!(
                "[{}]",
                items.iter().map(Self::repr).collect::<Vec<_>>().join(", ")
            ),
            QwebValue::Dict(entries) => format!(
                "{{{}}}",
                entries
                    .iter()
                    .map(|(key, value)| format!("{}: {}", Self::repr(key), Self::repr(value)))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            QwebValue::Records(records) => format!(
                "{}({})",
                records.model,
                records
                    .ids
                    .iter()
                    .map(|id| format!("{id},"))
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
            QwebValue::Lambda(_) => "<function <lambda>>".to_owned(),
            QwebValue::Module(name) => format!("<module '{name}'>"),
        }
    }

    /// `repr(value)`: strings quoted, the rest as `str()`.
    pub fn repr(value: &QwebValue) -> String {
        match value {
            QwebValue::Text(text) => {
                format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'"))
            }
            QwebValue::Markup(text) => format!("Markup('{}')", text.replace('\'', "\\'")),
            other => Self::text(other),
        }
    }

    /// What `t-out` writes: Markup as it is, every other value escaped.
    pub fn html(value: &QwebValue) -> String {
        match value {
            QwebValue::Markup(html) => html.to_string(),
            other => HtmlEscaper::escape(&Self::text(other)),
        }
    }

    /// Python's shortest repr of a float: `1.0`, `0.1`, `1e+20`.
    fn float(number: f64) -> String {
        if number.is_nan() {
            return "nan".to_owned();
        }
        if number.is_infinite() {
            return if number > 0.0 { "inf" } else { "-inf" }.to_owned();
        }
        if number.fract() == 0.0 && number.abs() < 1e16 {
            return format!("{number:.1}");
        }
        number.to_string()
    }
}
