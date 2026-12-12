use super::{FromFieldValue, ValueMismatch};
use crate::{CrisolError, Value};

pub trait Selection: Copy + 'static {
    const VARIANTS: &'static [Self];
    const OPTIONS: &'static [(&'static str, &'static str)];

    fn code(self) -> &'static str;
}

impl<S: Selection> FromFieldValue for S {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        value
            .as_text()
            .and_then(|code| {
                S::VARIANTS
                    .iter()
                    .copied()
                    .find(|variant| variant.code() == code)
            })
            .ok_or_else(|| {
                let codes: Vec<&str> = S::OPTIONS.iter().map(|(code, _)| *code).collect();
                ValueMismatch::error(&format!("one of {}", codes.join(", ")), value)
            })
    }
}

impl<S: Selection> From<S> for Value {
    fn from(selection: S) -> Self {
        Self::Text(selection.code().to_owned())
    }
}
