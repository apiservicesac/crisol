use crisol_core::CodeTerm;
use crisol_orm::Environment;

use crate::PhoneValidationModule;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhoneNumberError {
    Unparsable { number: String, reason: String },
    InvalidCountryPrefix { number: String },
    TooShort { number: String },
    TooLong { number: String },
    InvalidPrefix { number: String },
}

impl PhoneNumberError {
    pub const UNPARSABLE: CodeTerm = CodeTerm::new(
        PhoneValidationModule::NAME,
        "Unable to parse %(phone)s: %(error)s",
        file!(),
    );
    pub const INVALID_COUNTRY_PREFIX: CodeTerm = CodeTerm::new(
        PhoneValidationModule::NAME,
        "Impossible number %s: not a valid country prefix.",
        file!(),
    );
    pub const TOO_SHORT: CodeTerm = CodeTerm::new(
        PhoneValidationModule::NAME,
        "Impossible number %s: not enough digits.",
        file!(),
    );
    pub const TOO_LONG: CodeTerm = CodeTerm::new(
        PhoneValidationModule::NAME,
        "Impossible number %s: too many digits.",
        file!(),
    );
    pub const INVALID_PREFIX: CodeTerm = CodeTerm::new(
        PhoneValidationModule::NAME,
        "Invalid number %s: probably incorrect prefix.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 5] = [
        Self::UNPARSABLE,
        Self::INVALID_COUNTRY_PREFIX,
        Self::TOO_SHORT,
        Self::TOO_LONG,
        Self::INVALID_PREFIX,
    ];

    pub fn message(&self, environment: &Environment) -> String {
        match self {
            Self::Unparsable { number, reason } => environment
                .translate(&Self::UNPARSABLE)
                .replace("%(phone)s", number)
                .replace("%(error)s", reason),
            Self::InvalidCountryPrefix { number } => environment
                .translate(&Self::INVALID_COUNTRY_PREFIX)
                .replace("%s", number),
            Self::TooShort { number } => environment
                .translate(&Self::TOO_SHORT)
                .replace("%s", number),
            Self::TooLong { number } => {
                environment.translate(&Self::TOO_LONG).replace("%s", number)
            }
            Self::InvalidPrefix { number } => environment
                .translate(&Self::INVALID_PREFIX)
                .replace("%s", number),
        }
    }
}
