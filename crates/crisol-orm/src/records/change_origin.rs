/// What caused a change being propagated; creates have their own path
/// (`ChangePropagator::propagate_created`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeOrigin {
    Write,
    Unlink,
}
