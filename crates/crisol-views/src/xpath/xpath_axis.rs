#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum XPathAxis {
    Child,
    Descendant,
    SelfNode,
}
