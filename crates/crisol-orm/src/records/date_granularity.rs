use crisol_core::CrisolError;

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

    pub(crate) fn pattern(self) -> &'static str {
        match self {
            Self::Day => "YYYY-MM-DD",
            Self::Month => "YYYY-MM",
            Self::Year => "YYYY",
        }
    }
}
