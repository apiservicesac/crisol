/// A prefix operator of an expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOperator {
    Not,
    Negate,
    Plus,
}

impl UnaryOperator {
    /// The operator as Python writes it, with the space `not` needs.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Not => "not ",
            Self::Negate => "-",
            Self::Plus => "+",
        }
    }
}
