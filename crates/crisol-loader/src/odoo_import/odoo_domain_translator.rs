use serde_json::{Value as Json, json};

use crate::OdooDomain;

/// Translates the Python domains of Odoo record rules (`domain_force`,
/// `ir.access.domain`) into Crisol JSON domains. Literals, nested lists
/// and tuples, the `&`, `|` and `!` operators and the usual context names
/// (`user.id`, `company_ids`, `user.partner_id.id`...) are understood;
/// anything else (function calls, other attributes) is refused with the
/// reason, so the importer can leave the rule inactive.
pub struct OdooDomainTranslator<'a> {
    source: &'a str,
    position: usize,
}

impl<'a> OdooDomainTranslator<'a> {
    /// Odoo names and the placeholder each becomes.
    pub const CONTEXT_NAMES: [(&'static str, &'static str); 12] = [
        ("user.id", "${user_id}"),
        ("uid", "${user_id}"),
        ("user.partner_id.id", "${partner_id}"),
        ("user.partner_id", "${partner_id}"),
        ("company_id", "${company_id}"),
        ("user.company_id.id", "${company_id}"),
        ("company_ids", "${company_ids}"),
        ("user.company_ids.ids", "${company_ids}"),
        ("user.groups_id.ids", "${group_ids}"),
        ("user.group_ids.ids", "${group_ids}"),
        ("user.all_group_ids.ids", "${group_ids}"),
        ("time.strftime('%Y-%m-%d')", "${today}"),
    ];
    pub const ACCESS_OPERATOR: &'static str = "access";

    pub fn translate(source: &'a str) -> Result<OdooDomain, String> {
        let trimmed = source.trim();
        if trimmed.is_empty() {
            return Ok(OdooDomain::Records(None));
        }
        let mut translator = Self {
            source: trimmed,
            position: 0,
        };
        let value = translator.value()?;
        translator.skip_spaces();
        if translator.position != translator.source.len() {
            return Err(format!("unexpected text in `{source}`"));
        }
        let Json::Array(items) = value else {
            return Err(format!("`{source}` is not a list"));
        };
        if let [Json::Array(condition)] = items.as_slice()
            && condition.get(1).and_then(Json::as_str) == Some(Self::ACCESS_OPERATOR)
        {
            return condition
                .first()
                .and_then(Json::as_str)
                .map(|field| OdooDomain::Related(field.to_owned()))
                .ok_or_else(|| format!("invalid access condition in `{source}`"));
        }
        if items.iter().any(|item| {
            item.as_array().is_some_and(|condition| {
                condition.get(1).and_then(Json::as_str) == Some(Self::ACCESS_OPERATOR)
            })
        }) {
            return Err(format!(
                "the access operator is only supported alone, in `{source}`"
            ));
        }
        if items.is_empty() || items == [json!([1, "=", 1])] {
            return Ok(OdooDomain::Records(None));
        }
        Ok(OdooDomain::Records(Some(Json::Array(items).to_string())))
    }

    fn value(&mut self) -> Result<Json, String> {
        self.skip_spaces();
        match self.peek() {
            Some('[') | Some('(') => self.sequence(),
            Some('\'') | Some('"') => self.string().map(Json::String),
            Some(character) if character.is_ascii_digit() || character == '-' => self.number(),
            Some(_) => self.name(),
            None => Err("unexpected end of domain".to_owned()),
        }
    }

    fn sequence(&mut self) -> Result<Json, String> {
        let closing = if self.next() == Some('[') { ']' } else { ')' };
        let mut items = Vec::new();
        loop {
            self.skip_spaces();
            if self.peek() == Some(closing) {
                self.next();
                return Ok(Json::Array(items));
            }
            items.push(self.value()?);
            self.skip_spaces();
            match self.next() {
                Some(',') => continue,
                Some(found) if found == closing => return Ok(Json::Array(items)),
                _ => return Err(format!("expected `,` or `{closing}` in `{}`", self.source)),
            }
        }
    }

    fn string(&mut self) -> Result<String, String> {
        let quote = self.next().unwrap_or('\'');
        let mut text = String::new();
        while let Some(character) = self.next() {
            match character {
                '\\' => text.extend(self.next()),
                found if found == quote => return Ok(text),
                other => text.push(other),
            }
        }
        Err(format!("unterminated string in `{}`", self.source))
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.position;
        while self
            .peek()
            .is_some_and(|character| character.is_ascii_digit() || matches!(character, '-' | '.'))
        {
            self.next();
        }
        let text = &self.source[start..self.position];
        text.parse::<i64>()
            .map(Json::from)
            .or_else(|_| text.parse::<f64>().map(Json::from))
            .map_err(|_| format!("invalid number `{text}`"))
    }

    fn name(&mut self) -> Result<Json, String> {
        let start = self.position;
        let mut depth = 0usize;
        while let Some(character) = self.peek() {
            match character {
                '(' | '[' => depth += 1,
                ')' | ']' if depth > 0 => depth -= 1,
                ',' | ')' | ']' if depth == 0 => break,
                _ => {}
            }
            self.next();
        }
        let name = self.source[start..self.position].trim();
        match name {
            "True" => Ok(Json::Bool(true)),
            "False" | "None" => Ok(Json::Bool(false)),
            _ => Self::CONTEXT_NAMES
                .iter()
                .find(|(odoo, _)| *odoo == name)
                .map(|(_, placeholder)| Json::String((*placeholder).to_owned()))
                .ok_or_else(|| format!("`{name}` cannot be translated")),
        }
    }

    fn skip_spaces(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.next();
        }
    }

    fn peek(&self) -> Option<char> {
        self.source[self.position..].chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let character = self.peek()?;
        self.position += character.len_utf8();
        Some(character)
    }
}
