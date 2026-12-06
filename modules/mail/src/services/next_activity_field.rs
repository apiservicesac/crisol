/// Which value of a record's next activity a `mail.activity.mixin` field shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextActivityField {
    State,
    User,
    Type,
    Deadline,
    Summary,
}
