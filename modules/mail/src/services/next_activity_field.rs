#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextActivityField {
    State,
    User,
    Type,
    Deadline,
    Summary,
}
