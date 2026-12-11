pub struct Operation;

impl Operation {
    pub const READ: &'static str = "read";
    pub const CREATE: &'static str = "create";
    pub const WRITE: &'static str = "write";
    pub const UNLINK: &'static str = "unlink";
    pub const ARCHIVE: &'static str = "archive";
    pub const EXPORT: &'static str = "export";
    pub const IMPORT: &'static str = "import";
    pub const PRINT: &'static str = "print";
    pub const ALL: &'static str = "*";

    pub const STANDARD: [&'static str; 8] = [
        Self::READ,
        Self::CREATE,
        Self::WRITE,
        Self::UNLINK,
        Self::ARCHIVE,
        Self::EXPORT,
        Self::IMPORT,
        Self::PRINT,
    ];

    pub fn is_standard(operation: &str) -> bool {
        Self::STANDARD.contains(&operation)
    }

    pub fn is_valid_name(operation: &str) -> bool {
        operation == Self::ALL
            || (!operation.is_empty()
                && operation
                    .chars()
                    .next()
                    .is_some_and(|first| first.is_ascii_lowercase())
                && operation.chars().all(|character| {
                    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
                }))
    }

    pub fn from_permission<'a>(model: &str, permission: &'a str) -> Option<&'a str> {
        permission
            .strip_prefix(model)
            .and_then(|rest| rest.strip_prefix('.'))
            .filter(|operation| Self::is_valid_name(operation) && *operation != Self::ALL)
    }
}
