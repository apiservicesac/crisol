use crisol_expression::{
    BinaryOperator, ComparisonOperator, Expression, ExpressionError, ExpressionLiteral,
    ExpressionParser, UnaryOperator,
};

fn parse(source: &str) -> Expression {
    ExpressionParser::parse(source).expect("valid expression")
}

fn name(name: &str) -> Box<Expression> {
    Box::new(Expression::Name(name.to_owned()))
}

#[test]
fn python_precedence() {
    assert_eq!(
        parse("a or b and not c"),
        Expression::Or(
            name("a"),
            Box::new(Expression::And(
                name("b"),
                Box::new(Expression::Unary {
                    operator: UnaryOperator::Not,
                    operand: name("c"),
                }),
            )),
        )
    );
    assert_eq!(
        parse("1 + 2 * 3"),
        Expression::Binary {
            operator: BinaryOperator::Add,
            left: Box::new(Expression::Literal(ExpressionLiteral::Integer(1))),
            right: Box::new(Expression::Binary {
                operator: BinaryOperator::Multiply,
                left: Box::new(Expression::Literal(ExpressionLiteral::Integer(2))),
                right: Box::new(Expression::Literal(ExpressionLiteral::Integer(3))),
            }),
        }
    );
}

#[test]
fn comparisons_chain_and_read_not_in_and_is_not() {
    let Expression::Comparison { rest, .. } = parse("a < b not in c is not None") else {
        panic!("a comparison");
    };
    let operators: Vec<ComparisonOperator> = rest.iter().map(|(operator, _)| *operator).collect();
    assert_eq!(
        operators,
        [
            ComparisonOperator::Less,
            ComparisonOperator::NotIn,
            ComparisonOperator::IsNot
        ]
    );
}

#[test]
fn literals_and_dotted_names() {
    assert_eq!(
        parse("'it\\'s' 'joined'"),
        Expression::Literal(ExpressionLiteral::Text("it'sjoined".to_owned()))
    );
    assert_eq!(
        parse("1_000"),
        Expression::Literal(ExpressionLiteral::Integer(1000))
    );
    assert_eq!(
        parse("2.5e1"),
        Expression::Literal(ExpressionLiteral::Float(25.0))
    );
    assert_eq!(
        parse("user.partner_id.id").dotted_name().as_deref(),
        Some("user.partner_id.id")
    );
    assert_eq!(parse("f(x).y").dotted_name(), None);
}

#[test]
fn display_writes_python_that_parses_back_to_the_same_tree() {
    for source in [
        "state not in ('draft', 'sent') and not partner_id",
        "time.strftime('%Y-%m-%d')",
        "[(1, '=', 1), ('a', 'in', [1, 2.5, True, None])]",
        "{'a': x if y else -z, 'b': lambda r: r.name}",
        "records.filtered(lambda line: line.qty > 0)[0:2]",
        "-(1 + 2) ** 3 // 4 % 5",
        "('one',)",
        "f(a, key='value\\n')",
    ] {
        let parsed = parse(source);
        let written = parsed.to_string();
        assert_eq!(parse(&written), parsed, "{source} → {written}");
    }
    assert_eq!(
        parse("time.strftime(\"%Y-%m-%d\")").to_string(),
        "time.strftime('%Y-%m-%d')"
    );
}

#[test]
fn unsupported_or_unsafe_expressions_are_refused() {
    for source in [
        "",
        "1 +",
        "[x for x in y]",
        "a.__class__",
        "f'x'",
        "'open",
        "(a",
        "a b",
        "f(a=1, 2)",
        "a ? b",
    ] {
        assert!(
            matches!(
                ExpressionParser::parse(source),
                Err(ExpressionError::Syntax { .. })
            ),
            "{source} should be refused"
        );
    }
}
