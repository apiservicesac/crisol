#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SqlPiece {
    Text(String),
    Parameter(usize),
    Alias,
}
