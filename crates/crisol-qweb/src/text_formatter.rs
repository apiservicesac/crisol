use crate::{QwebError, QwebValue, ValueArithmetic, ValueDisplay};

/// Python's `'text %s' % values`: `%s`, `%r`, `%d`, `%i`, `%f` and `%.Nf`,
/// `%%`, with one value or a tuple of values.
pub struct TextFormatter;

impl TextFormatter {
    pub fn format(template: &str, arguments: &QwebValue) -> Result<String, QwebError> {
        let values: Vec<QwebValue> = match arguments {
            QwebValue::List(items) => items.iter().cloned().collect(),
            other => vec![other.clone()],
        };
        let mut values = values.into_iter();
        let mut formatted = String::with_capacity(template.len());
        let mut characters = template.chars().peekable();
        while let Some(character) = characters.next() {
            if character != '%' {
                formatted.push(character);
                continue;
            }
            let mut precision = String::new();
            if characters.peek() == Some(&'.') {
                characters.next();
                while let Some(digit) = characters.peek().filter(|digit| digit.is_ascii_digit()) {
                    precision.push(*digit);
                    characters.next();
                }
            }
            let conversion = characters
                .next()
                .ok_or_else(|| QwebError::evaluation("incomplete format"))?;
            if conversion == '%' {
                formatted.push('%');
                continue;
            }
            let value = values
                .next()
                .ok_or_else(|| QwebError::evaluation("not enough arguments for format string"))?;
            formatted.push_str(&Self::convert(conversion, &precision, &value)?);
        }
        if values.next().is_some() {
            return Err(QwebError::evaluation(
                "not all arguments converted during string formatting",
            ));
        }
        Ok(formatted)
    }

    fn convert(conversion: char, precision: &str, value: &QwebValue) -> Result<String, QwebError> {
        let number = || {
            ValueArithmetic::to_float(value).ok_or_else(|| {
                QwebError::evaluation(format!("a number is required, not {}", value.type_name()))
            })
        };
        Ok(match conversion {
            's' => ValueDisplay::text(value),
            'r' => ValueDisplay::repr(value),
            'd' | 'i' => format!("{}", number()?.trunc() as i64),
            'f' => {
                let digits: usize = precision.parse().unwrap_or(6);
                format!("{:.*}", digits, number()?)
            }
            other => {
                return Err(QwebError::evaluation(format!(
                    "unsupported format character `{other}`"
                )));
            }
        })
    }
}
