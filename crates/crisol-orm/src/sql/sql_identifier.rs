use crisol_core::CrisolError;

pub struct SqlIdentifier;

impl SqlIdentifier {
    pub const MAX_LENGTH: usize = 63;

    pub fn quote(name: &str) -> Result<String, CrisolError> {
        let valid = !name.is_empty()
            && name.len() <= Self::MAX_LENGTH
            && name
                .chars()
                .next()
                .is_some_and(|first| first.is_ascii_lowercase() || first == '_')
            && name.chars().all(|character| {
                character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
            });
        if valid {
            Ok(format!("\"{name}\""))
        } else {
            Err(CrisolError::InvalidDefinition(format!(
                "invalid SQL identifier `{name}`"
            )))
        }
    }

    pub fn qualified(alias: &str, name: &str) -> Result<String, CrisolError> {
        Ok(format!("{alias}.{}", Self::quote(name)?))
    }
}
