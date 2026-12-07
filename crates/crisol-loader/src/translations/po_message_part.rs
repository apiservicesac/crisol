/// The part of a `.po` message that continuation lines (`"..."`) extend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PoMessagePart {
    None,
    Context,
    Source,
    Translation,
}
