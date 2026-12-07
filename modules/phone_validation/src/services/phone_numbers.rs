use phonenumber::{ParseError, PhoneNumber, country};

use super::{PhoneCountry, PhoneFormat, PhoneNumberError};

/// Parses, validates and formats phone numbers with the metadata of
/// libphonenumber (the `phonenumber` crate), as Odoo's `phone_parse` and
/// `phone_format`: a national number is read for the given country, a
/// number written with `00` or without `+` that is too long is read again
/// as international.
pub struct PhoneNumbers;

impl PhoneNumbers {
    pub const INTERNATIONAL_PREFIX: &'static str = "+";
    pub const DIALED_INTERNATIONAL_PREFIX: &'static str = "00";

    /// The number, valid for its country.
    pub fn parse(number: &str, country: &PhoneCountry) -> Result<PhoneNumber, PhoneNumberError> {
        let trimmed = number.trim_start();
        match Self::parse_valid(number, country) {
            Err(
                error @ (PhoneNumberError::TooLong { .. } | PhoneNumberError::InvalidPrefix { .. }),
            ) if !trimmed.starts_with(Self::INTERNATIONAL_PREFIX) => {
                let international = format!(
                    "{}{}",
                    Self::INTERNATIONAL_PREFIX,
                    trimmed
                        .strip_prefix(Self::DIALED_INTERNATIONAL_PREFIX)
                        .unwrap_or(trimmed)
                );
                Self::parse_valid(&international, country).map_err(|_| error)
            }
            parsed => parsed,
        }
    }

    /// The number written in `format`; `National` keeps numbers of another
    /// country international, as Odoo does.
    pub fn format(
        number: &str,
        country: &PhoneCountry,
        format: PhoneFormat,
    ) -> Result<String, PhoneNumberError> {
        let parsed = Self::parse(number, country)?;
        let format = match format {
            PhoneFormat::National if country.phone_code != Some(parsed.code().value()) => {
                PhoneFormat::International
            }
            format => format,
        };
        Ok(parsed.format().mode(format.mode()).to_string())
    }

    /// `+51987654321`, or `None` when the number cannot be read.
    pub fn sanitize(number: &str, country: &PhoneCountry) -> Option<String> {
        Self::format(number, country, PhoneFormat::E164).ok()
    }

    fn parse_valid(number: &str, country: &PhoneCountry) -> Result<PhoneNumber, PhoneNumberError> {
        let region = country.code.parse::<country::Id>().ok();
        let parsed = phonenumber::parse(region, number).map_err(|error| match error {
            ParseError::InvalidCountryCode if number.trim_start().starts_with('+') => {
                PhoneNumberError::InvalidCountryPrefix {
                    number: number.to_owned(),
                }
            }
            ParseError::TooShortAfterIdd | ParseError::TooShortNsn => PhoneNumberError::TooShort {
                number: number.to_owned(),
            },
            ParseError::TooLong => PhoneNumberError::TooLong {
                number: number.to_owned(),
            },
            other => PhoneNumberError::Unparsable {
                number: number.to_owned(),
                reason: other.to_string(),
            },
        })?;
        if !phonenumber::is_valid(&parsed) {
            return Err(PhoneNumberError::InvalidPrefix {
                number: number.to_owned(),
            });
        }
        Ok(parsed)
    }
}
