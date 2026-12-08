use std::sync::Arc;

use crisol_expression::{
    BinaryOperator, ComparisonOperator, Expression, ExpressionLiteral, ExpressionParser,
    UnaryOperator,
};
use proptest::prelude::*;

const KEYWORDS: [&str; 9] = [
    "and", "or", "not", "in", "is", "if", "else", "lambda", "for",
];

fn name() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_]{0,5}".prop_filter("not a keyword", |name| !KEYWORDS.contains(&name.as_str()))
}

fn literal() -> impl Strategy<Value = ExpressionLiteral> {
    prop_oneof![
        Just(ExpressionLiteral::None),
        any::<bool>().prop_map(ExpressionLiteral::Boolean),
        (0..i64::MAX).prop_map(ExpressionLiteral::Integer),
        (0.0..1e12f64).prop_map(ExpressionLiteral::Float),
        "\\PC{0,8}".prop_map(ExpressionLiteral::Text),
    ]
}

fn comparison_operator() -> impl Strategy<Value = ComparisonOperator> {
    prop_oneof![
        Just(ComparisonOperator::Equal),
        Just(ComparisonOperator::NotEqual),
        Just(ComparisonOperator::Less),
        Just(ComparisonOperator::GreaterOrEqual),
        Just(ComparisonOperator::In),
        Just(ComparisonOperator::NotIn),
        Just(ComparisonOperator::Is),
        Just(ComparisonOperator::IsNot),
    ]
}

fn binary_operator() -> impl Strategy<Value = BinaryOperator> {
    prop_oneof![
        Just(BinaryOperator::Add),
        Just(BinaryOperator::Subtract),
        Just(BinaryOperator::Multiply),
        Just(BinaryOperator::Divide),
        Just(BinaryOperator::FloorDivide),
        Just(BinaryOperator::Modulo),
        Just(BinaryOperator::Power),
    ]
}

fn unary_operator() -> impl Strategy<Value = UnaryOperator> {
    prop_oneof![
        Just(UnaryOperator::Not),
        Just(UnaryOperator::Negate),
        Just(UnaryOperator::Plus),
    ]
}

/// Every kind of expression the parser builds, nested a few levels deep.
fn expression() -> impl Strategy<Value = Expression> {
    let leaf = prop_oneof![
        literal().prop_map(Expression::Literal),
        name().prop_map(Expression::Name),
    ];
    leaf.prop_recursive(4, 48, 4, |inner| {
        let boxed = inner.clone().prop_map(Box::new);
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..3).prop_map(Expression::List),
            prop::collection::vec(inner.clone(), 0..3).prop_map(Expression::Tuple),
            prop::collection::vec((inner.clone(), inner.clone()), 0..3).prop_map(Expression::Dict),
            (boxed.clone(), name())
                .prop_map(|(object, name)| Expression::Attribute { object, name }),
            (boxed.clone(), boxed.clone())
                .prop_map(|(object, index)| Expression::Subscript { object, index }),
            (
                boxed.clone(),
                prop::option::of(boxed.clone()),
                prop::option::of(boxed.clone())
            )
                .prop_map(|(object, start, stop)| Expression::Slice {
                    object,
                    start,
                    stop
                }),
            (
                boxed.clone(),
                prop::collection::vec(inner.clone(), 0..3),
                prop::collection::vec((name(), inner.clone()), 0..2)
            )
                .prop_map(|(function, arguments, keywords)| Expression::Call {
                    function,
                    arguments,
                    keywords
                }),
            (unary_operator(), boxed.clone())
                .prop_map(|(operator, operand)| Expression::Unary { operator, operand }),
            (binary_operator(), boxed.clone(), boxed.clone()).prop_map(
                |(operator, left, right)| Expression::Binary {
                    operator,
                    left,
                    right
                }
            ),
            (
                boxed.clone(),
                prop::collection::vec((comparison_operator(), inner.clone()), 1..3)
            )
                .prop_map(|(first, rest)| Expression::Comparison { first, rest }),
            (boxed.clone(), boxed.clone()).prop_map(|(left, right)| Expression::And(left, right)),
            (boxed.clone(), boxed.clone()).prop_map(|(left, right)| Expression::Or(left, right)),
            (boxed.clone(), boxed.clone(), boxed.clone()).prop_map(
                |(condition, then, otherwise)| Expression::Conditional {
                    condition,
                    then,
                    otherwise
                }
            ),
            (prop::collection::vec(name(), 0..3), inner).prop_map(|(parameters, body)| {
                Expression::Lambda {
                    parameters,
                    body: Arc::new(body),
                }
            }),
        ]
    })
}

proptest! {
    /// Any text is parsed or refused, never a panic.
    #[test]
    fn any_text_parses_or_fails_cleanly(source in "\\PC{0,40}") {
        let _ = ExpressionParser::parse(&source);
    }

    /// Texts made of the expression alphabet reach the parser's deeper paths.
    #[test]
    fn python_like_text_parses_or_fails_cleanly(
        source in "[a-c0-9 ()\\[\\]{},.:'=<>!+*/%-]{0,40}|(not |and |or |in |is |if |else |lambda )+[a-c]"
    ) {
        let _ = ExpressionParser::parse(&source);
    }

    /// Displayed as Python and parsed again, an expression stays the same tree.
    #[test]
    fn display_round_trips(expression in expression()) {
        let written = expression.to_string();
        let parsed = ExpressionParser::parse(&written);
        prop_assert_eq!(parsed.as_ref().ok(), Some(&expression), "{}", written);
    }
}
