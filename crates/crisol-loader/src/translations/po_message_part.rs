#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PoMessagePart {
    None,
    Context,
    Source,
    Translation,
}
