use std::borrow::Cow;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OperationName(Cow<'static, str>);

impl OperationName {
    pub(crate) fn new(name: &str) -> Option<Self> {
        Self::is_valid(name).then(|| Self(Cow::Owned(name.to_owned())))
    }

    pub(crate) const fn from_static(name: &'static str) -> Self {
        assert!(
            Self::is_valid(name),
            "an operation is named with lowercase letters, digits and underscores"
        );
        Self(Cow::Borrowed(name))
    }

    const fn is_valid(name: &str) -> bool {
        let bytes = name.as_bytes();
        if bytes.is_empty() || !bytes[0].is_ascii_lowercase() {
            return false;
        }
        let mut position = 1;
        while position < bytes.len() {
            let byte = bytes[position];
            if !byte.is_ascii_lowercase() && !byte.is_ascii_digit() && byte != b'_' {
                return false;
            }
            position += 1;
        }
        true
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}
