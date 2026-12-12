use serde::{Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrantEffect {
    Allow,
    Restrict,
    Deny,
}

impl GrantEffect {
    pub fn code(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Restrict => "restrict",
            Self::Deny => "deny",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        [Self::Allow, Self::Restrict, Self::Deny]
            .into_iter()
            .find(|effect| effect.code() == code)
    }
}

impl Serialize for GrantEffect {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}
