use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum JobState {
    Pending,
    Running,
    Done,
    Failed,
    Cancelled,
}
