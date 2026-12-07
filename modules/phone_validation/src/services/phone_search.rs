use crisol_core::{CodeTerm, CrisolError, Domain, DomainOperator};
use serde_json::Value as Json;

/// Searching a phone number however it was typed (Odoo's
/// `_search_phone_mobile_search`): the term loses its spaces, dots,
/// slashes, brackets and dashes, `00` becomes `+`, and it is looked for in
/// the sanitized number (E.164) as well as in the numbers as written.
pub struct PhoneSearch;

impl PhoneSearch {
    pub const SANITIZED_FIELD: &'static str = "phone_sanitized";
    pub const SEPARATORS: [char; 7] = [' ', '\\', '.', '/', '(', ')', '-'];
    /// Odoo's `_phone_search_min_length`.
    pub const MIN_LENGTH: usize = 3;
    pub const TOO_SHORT: CodeTerm = CodeTerm::new(
        "phone_validation",
        "Please enter at least 3 characters when searching a Phone number.",
        file!(),
    );

    pub fn domain(
        number_fields: &[&str],
        operator: DomainOperator,
        value: &Json,
    ) -> Result<Domain, CrisolError> {
        let negative = matches!(
            operator,
            DomainOperator::NotEqual | DomainOperator::NotLike | DomainOperator::NotInsensitiveLike
        );
        let text = value.as_str().map(str::trim).unwrap_or_default();
        if text.is_empty() {
            if !matches!(operator, DomainOperator::Equal | DomainOperator::NotEqual) {
                return Ok(Domain::all());
            }
            let set = Domain::Or(
                number_fields
                    .iter()
                    .copied()
                    .chain([Self::SANITIZED_FIELD])
                    .map(|field| {
                        Domain::condition(field, DomainOperator::NotEqual, Json::Bool(false))
                    })
                    .collect(),
            );
            let wants_set = negative != (value == &Json::Bool(true));
            return Ok(if wants_set {
                set
            } else {
                Domain::Not(Box::new(set))
            });
        }
        if text.chars().count() < Self::MIN_LENGTH {
            return Err(CrisolError::Validation(Self::TOO_SHORT.source.to_owned()));
        }
        let digits = Self::normalized(text).trim_start_matches('+').to_owned();
        let mut conditions = vec![Domain::condition(
            Self::SANITIZED_FIELD,
            DomainOperator::InsensitiveLike,
            Json::String(digits),
        )];
        conditions.extend(number_fields.iter().map(|field| {
            Domain::condition(
                field,
                DomainOperator::InsensitiveLike,
                Json::String(text.to_owned()),
            )
        }));
        let found = Domain::Or(conditions);
        Ok(if negative {
            Domain::Not(Box::new(found))
        } else {
            found
        })
    }

    /// The term without separators, `00…` written `+…`.
    pub fn normalized(text: &str) -> String {
        let compact: String = text
            .chars()
            .filter(|character| !Self::SEPARATORS.contains(character))
            .collect();
        match compact.strip_prefix("00") {
            Some(rest) => format!("+{rest}"),
            None => compact,
        }
    }
}
