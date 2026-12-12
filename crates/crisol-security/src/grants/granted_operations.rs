use std::fmt;

use crisol_orm::Operation;
use serde::{Serialize, Serializer};

use crate::SecurityError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GrantedOperations {
    every: bool,
    listed: Vec<Operation>,
}

impl GrantedOperations {
    pub const EVERY: &'static str = "*";

    pub fn parse(text: &str) -> Result<Self, SecurityError> {
        let mut operations = Self::default();
        for code in text
            .split(',')
            .map(str::trim)
            .filter(|code| !code.is_empty())
        {
            if code == Self::EVERY {
                operations.every = true;
                continue;
            }
            let operation = Operation::parse(code).ok_or_else(|| {
                SecurityError::InvalidPermission(format!("invalid operation `{code}`"))
            })?;
            operations.listed.push(operation);
        }
        Ok(operations)
    }

    pub fn covers(&self, operation: &Operation) -> bool {
        self.every || self.listed.contains(operation)
    }

    pub fn listed(&self) -> &[Operation] {
        &self.listed
    }

    pub fn is_empty(&self) -> bool {
        !self.every && self.listed.is_empty()
    }

    #[must_use]
    pub fn with(&self, operation: &Operation, granted: bool) -> Self {
        let keeps = |candidate: &Operation| {
            if candidate == operation {
                granted
            } else {
                self.covers(candidate)
            }
        };
        let standard = Operation::STANDARD.into_iter().filter(keeps);
        let named = self
            .listed
            .iter()
            .filter(|candidate| !candidate.is_standard())
            .cloned();
        Self {
            every: false,
            listed: standard.chain(named).collect(),
        }
    }

    fn codes(&self) -> impl Iterator<Item = &str> {
        self.every
            .then_some(Self::EVERY)
            .into_iter()
            .chain(self.listed.iter().map(Operation::code))
    }
}

impl fmt::Display for GrantedOperations {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.codes().collect::<Vec<_>>().join(","))
    }
}

impl Serialize for GrantedOperations {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.codes())
    }
}
