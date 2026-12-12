use super::DateGranularity;
use crate::{CrisolError, FieldKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupBy {
    pub field_name: String,
    pub granularity: Option<DateGranularity>,
}

impl GroupBy {
    const SEPARATOR: char = ':';

    pub fn field(field_name: &str) -> Self {
        Self {
            field_name: field_name.to_owned(),
            granularity: None,
        }
    }

    pub fn period(field_name: &str, granularity: DateGranularity) -> Self {
        Self {
            granularity: Some(granularity),
            ..Self::field(field_name)
        }
    }

    pub fn parse(text: &str) -> Result<Self, CrisolError> {
        Ok(match text.split_once(Self::SEPARATOR) {
            Some((field_name, granularity)) => {
                Self::period(field_name, DateGranularity::parse(granularity)?)
            }
            None => Self::field(text),
        })
    }

    pub fn granularity_for(
        &self,
        kind: &FieldKind,
    ) -> Result<Option<DateGranularity>, CrisolError> {
        match (kind, self.granularity) {
            (FieldKind::Date | FieldKind::DateTime, granularity) => {
                Ok(Some(granularity.unwrap_or(DateGranularity::Month)))
            }
            (_, None) => Ok(None),
            (_, Some(_)) => Err(CrisolError::InvalidGroupBy(format!(
                "`{}` is not a date and has no periods",
                self.field_name
            ))),
        }
    }
}
