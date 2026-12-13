use crisol_expression::{ExpressionError, ExpressionParser};
use crisol_qweb::{
    ExpressionEvaluator, QwebError, QwebRecords, QwebScope, QwebValue, ValueDisplay,
};

use crate::support::FakeContext;

async fn evaluate_in(source: &str, scope: &QwebScope, context: &mut FakeContext) -> QwebValue {
    let expression = ExpressionParser::parse(source).unwrap();
    ExpressionEvaluator::evaluate(&expression, scope, context)
        .await
        .unwrap()
}

async fn text(source: &str) -> String {
    ValueDisplay::text(&evaluate_in(source, &QwebScope::new(), &mut FakeContext::new()).await)
}

#[tokio::test]
async fn arithmetic_follows_python_precedence_and_types() {
    assert_eq!(text("1 + 2 * 3 ** 2").await, "19");
    assert_eq!(text("7 / 2").await, "3.5");
    assert_eq!(text("-7 // 2").await, "-4");
    assert_eq!(text("-7 % 3").await, "2");
    assert_eq!(text("2.0 * 3").await, "6.0");
    assert_eq!(text("'ab' * 2 + 'c'").await, "ababc");
    assert_eq!(text("[1, 2] + [3]").await, "[1, 2, 3]");
    assert_eq!(text("(1 + 2) * -3").await, "-9");
}

#[tokio::test]
async fn logic_returns_operands_and_comparisons_chain() {
    assert_eq!(text("0 or 'empty'").await, "empty");
    assert_eq!(text("'a' and 'b'").await, "b");
    assert_eq!(text("not ''").await, "True");
    assert_eq!(text("1 < 2 < 3").await, "True");
    assert_eq!(text("1 < 3 < 2").await, "False");
    assert_eq!(text("'b' in 'abc' and 4 not in [1, 2]").await, "True");
    assert_eq!(text("None is None and 1 == 1.0").await, "True");
    assert_eq!(text("'yes' if 2 > 1 else 'no'").await, "yes");
}

#[tokio::test]
async fn strings_lists_and_dicts_have_their_methods() {
    assert_eq!(text("'  Lima '.strip().upper()").await, "LIMA");
    assert_eq!(text("'a/b/c'.split('/')[-1]").await, "c");
    assert_eq!(text("', '.join(['x', 'y'])").await, "x, y");
    assert_eq!(
        text("'Invoice %s - %.2f' % ('F001', 3.14159)").await,
        "Invoice F001 - 3.14"
    );
    assert_eq!(text("'abcdef'[1:3]").await, "bc");
    assert_eq!(
        text("'%05d|%-4s|%4s|%+.1f|%05.1f' % (42, 'ab', 'cd', 2.25, -3.14)").await,
        "00042|ab  |  cd|+2.2|-03.1"
    );
    assert_eq!(text("{'a': 1}.get('b', 2)").await, "2");
    assert_eq!(text("{'a': 1}['a']").await, "1");
    assert_eq!(text("len('ñandú') + len([1, 2])").await, "7");
}

#[tokio::test]
async fn builtins_and_lambdas() {
    assert_eq!(text("sum(range(5))").await, "10");
    assert_eq!(text("max([3, 9, 4])").await, "9");
    assert_eq!(text("round(2.675, 1)").await, "2.7");
    assert_eq!(text("sorted([3, 1, 2], reverse=True)").await, "[3, 2, 1]");
    assert_eq!(text("(lambda x, y: x * y)(6, 7)").await, "42");
    assert_eq!(text("int('12') + float('0.5')").await, "12.5");
    assert_eq!(text("str(None) + str(True)").await, "NoneTrue");
}

#[tokio::test]
async fn unknown_names_are_none_and_errors_are_reported() {
    assert_eq!(text("missing").await, "None");
    let expression = ExpressionParser::parse("1 / 0").unwrap();
    let error =
        ExpressionEvaluator::evaluate(&expression, &QwebScope::new(), &mut FakeContext::new())
            .await
            .unwrap_err();
    assert_eq!(error, QwebError::Evaluation("division by zero".to_owned()));
    assert!(matches!(
        ExpressionParser::parse("[x for x in y]"),
        Err(ExpressionError::Syntax { .. })
    ));
    assert!(matches!(
        ExpressionParser::parse("1 +"),
        Err(ExpressionError::Syntax { .. })
    ));
}

#[tokio::test]
async fn markup_concatenation_escapes_text() {
    let scope = QwebScope::new().with("bold", QwebValue::markup("<b>x</b>"));
    let value = evaluate_in("bold + '<i>'", &scope, &mut FakeContext::new()).await;
    assert_eq!(value, QwebValue::markup("<b>x</b>&lt;i&gt;"));
}

#[tokio::test]
async fn recordsets_read_filter_map_and_sort_through_the_context() {
    let mut context = FakeContext::new()
        .record(
            "test.partner",
            1,
            vec![
                ("name", QwebValue::from("Ana")),
                ("city", QwebValue::from("Lima")),
                (
                    "parent_id",
                    QwebValue::Records(QwebRecords::new("test.partner", vec![3])),
                ),
            ],
        )
        .record(
            "test.partner",
            2,
            vec![
                ("name", QwebValue::from("Luis")),
                ("city", QwebValue::Boolean(false)),
                (
                    "parent_id",
                    QwebValue::Records(QwebRecords::new("test.partner", vec![3])),
                ),
            ],
        )
        .record(
            "test.partner",
            3,
            vec![
                ("name", QwebValue::from("Andes SAC")),
                ("city", QwebValue::from("Cusco")),
                (
                    "parent_id",
                    QwebValue::Records(QwebRecords::new("test.partner", vec![])),
                ),
            ],
        );
    let scope = QwebScope::new().with(
        "partners",
        QwebValue::Records(QwebRecords::new("test.partner", vec![2, 1])),
    );
    let render = |value: QwebValue| ValueDisplay::text(&value);
    assert_eq!(
        render(evaluate_in("partners.filtered('city')", &scope, &mut context).await),
        "test.partner(1,)"
    );
    assert_eq!(
        render(
            evaluate_in(
                "partners.filtered(lambda p: p.name.startswith('L')).ids",
                &scope,
                &mut context
            )
            .await
        ),
        "[2]"
    );
    assert_eq!(
        render(evaluate_in("partners.mapped('name')", &scope, &mut context).await),
        "['Luis', 'Ana']"
    );
    assert_eq!(
        render(evaluate_in("partners.mapped('parent_id.name')", &scope, &mut context).await),
        "['Andes SAC']"
    );
    assert_eq!(
        render(
            evaluate_in(
                "partners.sorted(key=lambda p: p.name).mapped('name')",
                &scope,
                &mut context
            )
            .await
        ),
        "['Ana', 'Luis']"
    );
    assert_eq!(
        render(evaluate_in("partners.sorted().ids", &scope, &mut context).await),
        "[1, 2]"
    );
    assert_eq!(
        render(
            evaluate_in(
                "len(partners) == 2 and partners[1].parent_id.city",
                &scope,
                &mut context
            )
            .await
        ),
        "Cusco"
    );
}
