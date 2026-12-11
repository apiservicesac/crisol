use crate::CodeTerm;

/// A message for the user, not translated yet: a module's `CodeTerm` and
/// the values of its `%s` placeholders, in order (Odoo's
/// `_("...", value)`). Code without an environment, such as a model
/// constraint, answers one; whoever has the environment translates it
/// (`Environment::user_error`).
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

    /// The value of the next `%s`.
    pub fn argument(mut self, value: impl Into<String>) -> Self {
        self.arguments.push(value.into());
        self
    }

    /// The translated text with the arguments in place of its placeholders.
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
