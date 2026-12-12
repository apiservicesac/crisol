use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FieldPath {
    text: String,
}

impl FieldPath {
    const SEPARATOR: char = '.';

    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_owned(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn hops(&self) -> impl Iterator<Item = &str> {
        self.text.split(Self::SEPARATOR)
    }

    pub fn first(&self) -> &str {
        self.text
            .split_once(Self::SEPARATOR)
            .map_or(&self.text, |(first, _)| first)
    }

    pub fn last(&self) -> &str {
        self.text
            .rsplit_once(Self::SEPARATOR)
            .map_or(&self.text, |(_, last)| last)
    }

    pub fn is_nested(&self) -> bool {
        self.text.contains(Self::SEPARATOR)
    }

    pub fn links(&self) -> impl Iterator<Item = &str> {
        self.text
            .rsplit_once(Self::SEPARATOR)
            .into_iter()
            .flat_map(|(links, _)| links.split(Self::SEPARATOR))
    }

    pub fn after_first(&self) -> Option<Self> {
        self.text
            .split_once(Self::SEPARATOR)
            .map(|(_, rest)| Self::new(rest))
    }

    pub fn before_last(&self) -> Option<Self> {
        self.text
            .rsplit_once(Self::SEPARATOR)
            .map(|(links, _)| Self::new(links))
    }

    pub fn then(&self, hop: &str) -> Self {
        Self {
            text: format!("{}{}{hop}", self.text, Self::SEPARATOR),
        }
    }

    pub fn replacing_first(&self, expansion: &Self) -> Self {
        match self.text.split_once(Self::SEPARATOR) {
            Some((_, rest)) => expansion.then(rest),
            None => expansion.clone(),
        }
    }
}

impl fmt::Display for FieldPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}
