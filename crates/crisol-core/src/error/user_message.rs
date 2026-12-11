use crate::CodeTerm;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserMessage {
    pub term: CodeTerm,
    pub arguments: Vec<String>,
}

impl UserMessage {
    pub(crate) const PLACEHOLDER: &'static str = "%s";

    pub fn new(term: CodeTerm) -> Self {
        Self {
            term,
            arguments: Vec::new(),
        }
    }

    pub fn argument(mut self, value: impl Into<String>) -> Self {
        self.arguments.push(value.into());
        self
    }

    pub fn render(&self, translated: &str) -> String {
        let mut text = String::new();
        let mut rest = translated;
        let mut arguments = self.arguments.iter();
        while let Some(index) = rest.find(Self::PLACEHOLDER) {
            text.push_str(&rest[..index]);
            text.push_str(arguments.next().map_or(Self::PLACEHOLDER, String::as_str));
            rest = &rest[index + Self::PLACEHOLDER.len()..];
        }
        text.push_str(rest);
        text
    }
}

impl From<CodeTerm> for UserMessage {
    fn from(term: CodeTerm) -> Self {
        Self::new(term)
    }
}
