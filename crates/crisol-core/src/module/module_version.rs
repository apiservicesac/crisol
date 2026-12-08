use std::cmp::Ordering;
use std::fmt;

use crate::CrisolError;

/// A module version as its manifest writes it (`1.1.0`, Odoo's
/// `19.0.1.1`): numbers separated by dots, compared number by number, a
/// missing number counting as 0 (`1.1` equals `1.1.0`).
#[derive(Debug, Clone, Eq)]
pub struct ModuleVersion {
    numbers: Vec<u64>,
}

impl ModuleVersion {
    pub const SEPARATOR: char = '.';

    pub fn parse(text: &str) -> Result<Self, CrisolError> {
        let numbers = text
            .trim()
            .split(Self::SEPARATOR)
            .map(|part| part.parse::<u64>())
            .collect::<Result<Vec<u64>, _>>()
            .map_err(|_| CrisolError::Manifest(format!("`{text}` is not a version")))?;
        Ok(Self { numbers })
    }

    fn number(&self, position: usize) -> u64 {
        self.numbers.get(position).copied().unwrap_or_default()
    }
}

impl Ord for ModuleVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        let length = self.numbers.len().max(other.numbers.len());
        (0..length)
            .map(|position| self.number(position).cmp(&other.number(position)))
            .find(|ordering| ordering.is_ne())
            .unwrap_or(Ordering::Equal)
    }
}

impl PartialOrd for ModuleVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for ModuleVersion {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl fmt::Display for ModuleVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let numbers: Vec<String> = self.numbers.iter().map(u64::to_string).collect();
        formatter.write_str(&numbers.join("."))
    }
}
