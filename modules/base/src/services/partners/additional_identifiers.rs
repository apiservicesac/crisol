use crisol_core::{CodeTerm, UserMessage};
use crisol_orm::Environment;
use serde_json::{Value as Json, json};

use crate::BaseModule;

pub struct AdditionalIdentifiers;

struct IdentifierType {
    key: &'static str,
    label: CodeTerm,
    placeholder: &'static str,
    invalid: CodeTerm,
    check: fn(&str) -> bool,
}

impl AdditionalIdentifiers {
    pub const GLN: CodeTerm =
        CodeTerm::new(BaseModule::NAME, "GLN (Global Location Number)", file!());
    pub const DUNS: CodeTerm = CodeTerm::new(BaseModule::NAME, "DUNS Number", file!());
    pub const LEI: CodeTerm =
        CodeTerm::new(BaseModule::NAME, "LEI (Legal Entity Identifier)", file!());
    pub const OTHER: CodeTerm = CodeTerm::new(BaseModule::NAME, "Other", file!());
    pub const INVALID_GLN: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "A GLN has 13 digits and a valid check digit.",
        file!(),
    );
    pub const INVALID_DUNS: CodeTerm =
        CodeTerm::new(BaseModule::NAME, "A DUNS number has 9 digits.", file!());
    pub const INVALID_LEI: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "A LEI has 20 letters and digits and a valid check code.",
        file!(),
    );
    pub const INVALID_OTHER: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "The additional identifiers must be text, by known type.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 8] = [
        Self::GLN,
        Self::DUNS,
        Self::LEI,
        Self::OTHER,
        Self::INVALID_GLN,
        Self::INVALID_DUNS,
        Self::INVALID_LEI,
        Self::INVALID_OTHER,
    ];
    const TYPES: [IdentifierType; 4] = [
        IdentifierType {
            key: "GLN",
            label: Self::GLN,
            placeholder: "7750123000014",
            invalid: Self::INVALID_GLN,
            check: Self::valid_gln,
        },
        IdentifierType {
            key: "DUNS",
            label: Self::DUNS,
            placeholder: "91-234-5678",
            invalid: Self::INVALID_DUNS,
            check: Self::valid_duns,
        },
        IdentifierType {
            key: "LEI",
            label: Self::LEI,
            placeholder: "5493001KJTIIGC8Y1R12",
            invalid: Self::INVALID_LEI,
            check: Self::valid_lei,
        },
        IdentifierType {
            key: "OTHER",
            label: Self::OTHER,
            placeholder: "",
            invalid: Self::INVALID_OTHER,
            check: Self::valid_other,
        },
    ];

    pub fn types(environment: &Environment) -> Json {
        Json::Array(
            Self::TYPES
                .iter()
                .map(|kind| {
                    json!({
                        "key": kind.key,
                        "label": environment.translate(&kind.label),
                        "placeholder": kind.placeholder,
                    })
                })
                .collect(),
        )
    }

    pub fn validate(identifiers: Option<&Json>) -> Result<(), UserMessage> {
        let Some(identifiers) = identifiers.filter(|value| !value.is_null()) else {
            return Ok(());
        };
        let Some(entries) = identifiers.as_object() else {
            return Err(UserMessage::new(Self::INVALID_OTHER));
        };
        for (key, value) in entries {
            let Some(kind) = Self::TYPES.iter().find(|kind| kind.key == key) else {
                return Err(UserMessage::new(Self::INVALID_OTHER));
            };
            let Some(text) = value.as_str() else {
                return Err(UserMessage::new(Self::INVALID_OTHER));
            };
            if !(kind.check)(text.trim()) {
                return Err(UserMessage::new(kind.invalid));
            }
        }
        Ok(())
    }

    fn digits(text: &str) -> Option<Vec<u32>> {
        text.chars()
            .filter(|character| !matches!(character, ' ' | '-'))
            .map(|character| character.to_digit(10))
            .collect()
    }

    fn valid_gln(text: &str) -> bool {
        let Some(digits) = Self::digits(text) else {
            return false;
        };
        let Some((check, body)) = digits.split_last().filter(|_| digits.len() == 13) else {
            return false;
        };
        let sum: u32 = body
            .iter()
            .rev()
            .enumerate()
            .map(|(position, digit)| if position % 2 == 0 { digit * 3 } else { *digit })
            .sum();
        (10 - sum % 10) % 10 == *check
    }

    fn valid_duns(text: &str) -> bool {
        Self::digits(text).is_some_and(|digits| digits.len() == 9)
    }

    fn valid_lei(text: &str) -> bool {
        let code = text.to_ascii_uppercase();
        if code.len() != 20
            || !code
                .chars()
                .all(|character| character.is_ascii_alphanumeric())
        {
            return false;
        }
        let remainder = code.chars().fold(0u64, |remainder, character| {
            let value = u64::from(character.to_digit(36).unwrap_or_default());
            let width = if value >= 10 { 100 } else { 10 };
            (remainder * width + value) % 97
        });
        remainder == 1
    }

    fn valid_other(text: &str) -> bool {
        !text.is_empty()
    }
}
