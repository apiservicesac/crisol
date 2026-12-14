use super::StreetParts;

pub struct StreetFormat;

enum Token<'a> {
    Field(&'a str),
    Literal(&'a str),
}

impl StreetFormat {
    pub const DEFAULT: &'static str = "%(street_name)s %(street_number)s/%(street_number2)s";
    pub const NAME: &'static str = "street_name";
    pub const NUMBER: &'static str = "street_number";
    pub const NUMBER2: &'static str = "street_number2";

    pub fn parse(street: &str, format: &str) -> StreetParts {
        let tokens = Self::tokens(format);
        let mut parts = StreetParts::default();
        let mut rest = street.trim();
        for (index, token) in tokens.iter().enumerate() {
            match token {
                Token::Literal(literal) => {
                    if let Some(stripped) = rest.strip_prefix(literal) {
                        rest = stripped;
                    }
                }
                Token::Field(field) => {
                    let next = tokens[index + 1..].iter().find_map(|token| match token {
                        Token::Literal(literal) if !literal.is_empty() => Some(*literal),
                        _ => None,
                    });
                    let value = match next {
                        Some(separator) if *field == Self::NAME => match rest.rfind(separator) {
                            Some(position)
                                if Self::starts_number(&rest[position + separator.len()..]) =>
                            {
                                let value = &rest[..position];
                                rest = &rest[position..];
                                value
                            }
                            _ => std::mem::take(&mut rest),
                        },
                        Some(separator) => match rest.find(separator) {
                            Some(position) => {
                                let value = &rest[..position];
                                rest = &rest[position..];
                                value
                            }
                            None => std::mem::take(&mut rest),
                        },
                        None => std::mem::take(&mut rest),
                    };
                    Self::assign(&mut parts, field, value.trim());
                }
            }
        }
        parts
    }

    pub fn compose(format: &str, parts: &StreetParts) -> String {
        let mut composed = String::new();
        let tokens = Self::tokens(format);
        let mut pending = String::new();
        for token in &tokens {
            match token {
                Token::Literal(literal) => pending.push_str(literal),
                Token::Field(field) => {
                    let value = Self::value(parts, field);
                    if value.is_empty() {
                        pending.clear();
                        continue;
                    }
                    if !composed.is_empty() {
                        composed.push_str(&pending);
                    }
                    pending.clear();
                    composed.push_str(value);
                }
            }
        }
        composed.trim().to_owned()
    }

    fn tokens(format: &str) -> Vec<Token<'_>> {
        let mut tokens = Vec::new();
        let mut rest = format;
        while let Some(start) = rest.find("%(") {
            if start > 0 {
                tokens.push(Token::Literal(&rest[..start]));
            }
            let after = &rest[start + 2..];
            let Some(end) = after.find(")s") else {
                tokens.push(Token::Literal(&rest[start..]));
                return tokens;
            };
            tokens.push(Token::Field(&after[..end]));
            rest = &after[end + 2..];
        }
        if !rest.is_empty() {
            tokens.push(Token::Literal(rest));
        }
        tokens
    }

    fn starts_number(text: &str) -> bool {
        text.trim_start()
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_digit())
    }

    fn assign(parts: &mut StreetParts, field: &str, value: &str) {
        match field {
            Self::NAME => parts.name = value.to_owned(),
            Self::NUMBER => parts.number = value.to_owned(),
            Self::NUMBER2 => parts.number2 = value.to_owned(),
            _ => {}
        }
    }

    fn value<'a>(parts: &'a StreetParts, field: &str) -> &'a str {
        match field {
            Self::NAME => &parts.name,
            Self::NUMBER => &parts.number,
            Self::NUMBER2 => &parts.number2,
            _ => "",
        }
    }
}
