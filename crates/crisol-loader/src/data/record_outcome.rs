/// What loading one data record did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecordOutcome {
    Created,
    Updated,
    /// A `noupdate` record that already exists: left untouched.
    Kept,
}
