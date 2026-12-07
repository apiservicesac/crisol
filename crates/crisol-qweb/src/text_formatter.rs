use crate::{QwebError, QwebValue, ValueArithmetic, ValueDisplay};

/// Python's `'text %s' % values`: the conversions `%s`, `%r`, `%d`, `%i`
/// and `%f`, with flags (`-`, `0`, `+`, space), a width and a precision
/// (`%05d`, `%-10s`, `%.2f`), and `%%`; one value or a tuple of values.
pub(crate) struct TextFormatter;

impl TextFormatter {
    const FLAGS: [char; 4] = ['-', '0', '+', ' '];

    pub(crate) fn format(template: &str, arguments: &QwebValue) -> Result<String, QwebError> {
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
            let mut flags = String::new();
            while let Some(flag) = characters.peek().filter(|flag| Self::FLAGS.contains(flag)) {
                flags.push(*flag);
                characters.next();
            }
            let mut width = String::new();
            while let Some(digit) = characters.peek().filter(|digit| digit.is_ascii_digit()) {
                width.push(*digit);
                characters.next();
            }
            let mut precision = None;
            if characters.peek() == Some(&'.') {
                characters.next();
                let mut digits = String::new();
                while let Some(digit) = characters.peek().filter(|digit| digit.is_ascii_digit()) {
                    digits.push(*digit);
                    characters.next();
                }
                precision = Some(digits.parse().unwrap_or(0));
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
            let text = Self::convert(conversion, precision, &flags, &value)?;
            formatted.push_str(&Self::pad(
                text,
                &flags,
                width.parse().unwrap_or(0),
                conversion != 's' && conversion != 'r',
            ));
        }
        if values.next().is_some() {
            return Err(QwebError::evaluation(
                "not all arguments converted during string formatting",
            ));
        }
        Ok(formatted)
    }

    fn convert(
        conversion: char,
        precision: Option<usize>,
        flags: &str,
        value: &QwebValue,
    ) -> Result<String, QwebError> {
        let number = || {
            ValueArithmetic::to_float(value).ok_or_else(|| {
                QwebError::evaluation(format!("a number is required, not {}", value.type_name()))
            })
        };
        let signed = |text: String, negative: bool| match (negative, flags) {
            (false, flags) if flags.contains('+') => format!("+{text}"),
            (false, flags) if flags.contains(' ') => format!(" {text}"),
            _ => text,
        };
        Ok(match conversion {
            's' => ValueDisplay::text(value),
            'r' => ValueDisplay::repr(value),
            'd' | 'i' => {
                let number = number()?.trunc() as i64;
                signed(number.to_string(), number < 0)
            }
            'f' => {
                let number = number()?;
                signed(
                    format!("{:.*}", precision.unwrap_or(6), number),
                    number < 0.0,
                )
            }
            other => {
                return Err(QwebError::evaluation(format!(
                    "unsupported format character `{other}`"
                )));
            }
        })
    }

    /// Pads to the width: left-justified with `-`, zeros after the sign with
    /// `0` (numbers only), spaces on the left otherwise.
    fn pad(text: String, flags: &str, width: usize, numeric: bool) -> String {
        let length = text.chars().count();
        if length >= width {
            return text;
        }
        let missing = width - length;
        if flags.contains('-') {
            return format!("{text}{}", " ".repeat(missing));
        }
        if flags.contains('0') && numeric {
            let sign_length = usize::from(text.starts_with(['-', '+', ' ']));
            let (sign, digits) = text.split_at(sign_length);
            return format!("{sign}{}{digits}", "0".repeat(missing));
        }
        format!("{}{text}", " ".repeat(missing))
    }
}
