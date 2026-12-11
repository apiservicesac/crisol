use crisol_core::CrisolError;

/// How date and datetime fields are bucketed when grouping (`date_order:month`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DateGranularity {
    Day,
    Month,
    Year,
}

impl DateGranularity {
    pub(crate) fn parse(text: &str) -> Result<Self, CrisolError> {
        match text {
            "day" => Ok(Self::Day),
            "month" => Ok(Self::Month),
            "year" => Ok(Self::Year),
            other => Err(CrisolError::InvalidDomain(format!(
                "unknown date grouping `{other}`"
            ))),
        }
    }

    /// `to_char` pattern of the bucket label, e.g. `2026-12` for months.
    pub(crate) fn pattern(self) -> &'static str {
        match self {
            Self::Day => "YYYY-MM-DD",
            Self::Month => "YYYY-MM",
            Self::Year => "YYYY",
        }
    }
}
