use chrono::Utc;

use crate::{QwebError, QwebValue, ValueDisplay, ValueIterator};

/// The methods of strings, lists, dicts, dates and the `time` module that
/// templates call.
pub struct ValueMethods;

impl ValueMethods {
    pub const TIME_MODULE: &'static str = "time";

    pub fn call(
        value: &QwebValue,
        name: &str,
        arguments: &[QwebValue],
    ) -> Result<QwebValue, QwebError> {
        let text_argument = |position: usize| {
            arguments
                .get(position)
                .and_then(QwebValue::as_text)
                .ok_or_else(|| QwebError::evaluation(format!("{name}() needs a string argument")))
        };
        match (value, name) {
            (QwebValue::Text(text) | QwebValue::Markup(text), _) => {
                let markup = matches!(value, QwebValue::Markup(_));
                let wrap = |result: String| match markup {
                    true => QwebValue::markup(result),
                    false => QwebValue::from(result),
                };
                Ok(match name {
                    "upper" => wrap(text.to_uppercase()),
                    "lower" => wrap(text.to_lowercase()),
                    "strip" => wrap(text.trim().to_owned()),
                    "lstrip" => wrap(text.trim_start().to_owned()),
                    "rstrip" => wrap(text.trim_end().to_owned()),
                    "title" => wrap(Self::title(text)),
                    "capitalize" => wrap(Self::capitalize(text)),
                    "replace" => wrap(text.replace(text_argument(0)?, text_argument(1)?)),
                    "startswith" => QwebValue::Boolean(text.starts_with(text_argument(0)?)),
                    "endswith" => QwebValue::Boolean(text.ends_with(text_argument(0)?)),
                    "split" => QwebValue::list(match arguments.first() {
                        Some(_) => text.split(text_argument(0)?).map(QwebValue::from).collect(),
                        None => text.split_whitespace().map(QwebValue::from).collect(),
                    }),
                    "splitlines" => QwebValue::list(text.lines().map(QwebValue::from).collect()),
                    "join" => {
                        let items = ValueIterator::items(arguments.first().ok_or_else(|| {
                            QwebError::evaluation("join() takes exactly one argument")
                        })?)?;
                        wrap(
                            items
                                .iter()
                                .map(ValueDisplay::text)
                                .collect::<Vec<_>>()
                                .join(text),
                        )
                    }
                    "find" => QwebValue::Integer(
                        text.find(text_argument(0)?)
                            .map_or(-1, |position| text[..position].chars().count() as i64),
                    ),
                    "isdigit" => QwebValue::Boolean(
                        !text.is_empty()
                            && text.chars().all(|character| character.is_ascii_digit()),
                    ),
                    _ => return Err(Self::unknown(value, name)),
                })
            }
            (QwebValue::Dict(entries), "get") => {
                let key = arguments
                    .first()
                    .ok_or_else(|| QwebError::evaluation("get() takes a key"))?;
                Ok(entries
                    .iter()
                    .find(|(candidate, _)| crate::ValueComparison::equal(candidate, key))
                    .map(|(_, found)| found.clone())
                    .or_else(|| arguments.get(1).cloned())
                    .unwrap_or(QwebValue::None))
            }
            (QwebValue::Dict(entries), "keys") => Ok(QwebValue::list(
                entries.iter().map(|(key, _)| key.clone()).collect(),
            )),
            (QwebValue::Dict(entries), "values") => Ok(QwebValue::list(
                entries.iter().map(|(_, entry)| entry.clone()).collect(),
            )),
            (QwebValue::Dict(entries), "items") => Ok(QwebValue::list(
                entries
                    .iter()
                    .map(|(key, entry)| QwebValue::list(vec![key.clone(), entry.clone()]))
                    .collect(),
            )),
            (QwebValue::List(items), "index") => {
                let wanted = arguments
                    .first()
                    .ok_or_else(|| QwebError::evaluation("index() takes a value"))?;
                items
                    .iter()
                    .position(|item| crate::ValueComparison::equal(item, wanted))
                    .map(|position| QwebValue::Integer(position as i64))
                    .ok_or_else(|| QwebError::evaluation("value is not in list"))
            }
            (QwebValue::List(items), "count") => {
                let wanted = arguments
                    .first()
                    .ok_or_else(|| QwebError::evaluation("count() takes a value"))?;
                Ok(QwebValue::Integer(
                    items
                        .iter()
                        .filter(|item| crate::ValueComparison::equal(item, wanted))
                        .count() as i64,
                ))
            }
            (QwebValue::Date(date), "strftime") => {
                Ok(QwebValue::from(date.format(text_argument(0)?).to_string()))
            }
            (QwebValue::DateTime(moment), "strftime") => Ok(QwebValue::from(
                moment.format(text_argument(0)?).to_string(),
            )),
            (QwebValue::Date(date), "isoformat") => Ok(QwebValue::from(date.to_string())),
            (QwebValue::DateTime(moment), "isoformat") => Ok(QwebValue::from(
                moment.format("%Y-%m-%dT%H:%M:%S").to_string(),
            )),
            (QwebValue::Module(module), "strftime") if module.as_ref() == Self::TIME_MODULE => Ok(
                QwebValue::from(Utc::now().format(text_argument(0)?).to_string()),
            ),
            _ => Err(Self::unknown(value, name)),
        }
    }

    fn title(text: &str) -> String {
        let mut titled = String::with_capacity(text.len());
        let mut start_of_word = true;
        for character in text.chars() {
            if character.is_alphabetic() {
                match start_of_word {
                    true => titled.extend(character.to_uppercase()),
                    false => titled.extend(character.to_lowercase()),
                }
                start_of_word = false;
            } else {
                titled.push(character);
                start_of_word = true;
            }
        }
        titled
    }

    fn capitalize(text: &str) -> String {
        let mut characters = text.chars();
        match characters.next() {
            Some(first) => first
                .to_uppercase()
                .chain(characters.flat_map(char::to_lowercase))
                .collect(),
            None => String::new(),
        }
    }

    fn unknown(value: &QwebValue, name: &str) -> QwebError {
        QwebError::evaluation(format!(
            "'{}' object has no attribute '{name}'",
            value.type_name()
        ))
    }
}
