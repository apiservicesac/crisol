use phonenumber::{ParseError, PhoneNumber, country};

use super::{PhoneCountry, PhoneFormat, PhoneNumberError};

pub struct PhoneNumbers;

impl PhoneNumbers {
    pub const INTERNATIONAL_PREFIX: &'static str = "+";
    pub const DIALED_INTERNATIONAL_PREFIX: &'static str = "00";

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
