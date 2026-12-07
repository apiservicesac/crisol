/// How an XPath step reaches its candidates from the context node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum XPathAxis {
    /// `a/b`: children of the context.
    Child,
    /// `a//b`: children of the context or of any of its descendants.
    Descendant,
    /// `.`: the context itself.
    SelfNode,
}
