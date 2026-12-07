use crisol_core::CodeTerm;
use crisol_orm::Environment;

/// Why a phone number cannot be read, with Odoo's messages
/// (`phone_validation.tools.phone_validation.phone_parse`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhoneNumberError {
    /// The text is not a number the parser can read, with its reason.
    Unparsable {
        number: String,
        reason: String,
    },
    InvalidCountryPrefix {
        number: String,
    },
    TooShort {
        number: String,
    },
    TooLong {
        number: String,
    },
    /// Possible but not valid for its country.
    InvalidPrefix {
        number: String,
    },
}

impl PhoneNumberError {
    pub const UNPARSABLE: CodeTerm = CodeTerm::new(
        "phone_validation",
        "Unable to parse %(phone)s: %(error)s",
        file!(),
    );
    pub const INVALID_COUNTRY_PREFIX: CodeTerm = CodeTerm::new(
        "phone_validation",
        "Impossible number %s: not a valid country prefix.",
        file!(),
    );
    pub const TOO_SHORT: CodeTerm = CodeTerm::new(
        "phone_validation",
        "Impossible number %s: not enough digits.",
        file!(),
    );
    pub const TOO_LONG: CodeTerm = CodeTerm::new(
        "phone_validation",
        "Impossible number %s: too many digits.",
        file!(),
    );
    pub const INVALID_PREFIX: CodeTerm = CodeTerm::new(
        "phone_validation",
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

    /// The message in the environment's language.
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
