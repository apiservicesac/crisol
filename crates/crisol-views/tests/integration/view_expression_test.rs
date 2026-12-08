use crisol_expression::ComparisonOperator;
use crisol_views::{
    ViewError, ViewExpression, ViewExpressionCompiler, ViewExpressionParser, ViewLiteral,
    XmlDocumentParser,
};
use serde_json::{Value, json};

fn compile(expression: &str) -> Value {
    ViewExpressionParser::parse(expression)
        .expect("valid expression")
        .to_json()
}

#[test]
fn not_in_tuple_and_not_field() {
    assert_eq!(
        compile("state not in ('draft', 'sent') and not partner_id"),
        json!({
            "op": "and",
            "left": {"op": "not in", "left": {"field": "state"}, "right": {"list": ["draft", "sent"]}},
            "right": {"op": "not", "operand": {"field": "partner_id"}}
        })
    );
}

#[test]
fn literals() {
    assert_eq!(compile("1"), json!({"value": 1}));
    assert_eq!(compile("True"), json!({"value": true}));
    assert_eq!(compile("None"), json!({"value": null}));
    assert_eq!(
        compile("amount_total > -1.5"),
        json!({"op": ">", "left": {"field": "amount_total"}, "right": {"value": -1.5}})
    );
    assert_eq!(
        compile(r#"name == "it's""#),
        json!({"op": "==", "left": {"field": "name"}, "right": {"value": "it's"}})
    );
    assert_eq!(
        compile(r"name == 'a\'b'"),
        json!({"op": "==", "left": {"field": "name"}, "right": {"value": "a'b"}})
    );
}

#[test]
fn lists_and_tuples() {
    assert_eq!(
        compile("state in ['draft', 1, 2.5, False, None]"),
        json!({
            "op": "in", "left": {"field": "state"}, "right": {"list": ["draft", 1, 2.5, false, null]}
        })
    );
    assert_eq!(
        compile("state in ('draft',)"),
        json!({"op": "in", "left": {"field": "state"}, "right": {"list": ["draft"]}})
    );
    assert_eq!(
        compile("state in ()"),
        json!({"op": "in", "left": {"field": "state"}, "right": {"list": []}})
    );
}

#[test]
fn every_comparison_operator() {
    for symbol in ["==", "!=", "<", "<=", ">", ">="] {
        assert_eq!(compile(&format!("a {symbol} 0"))["op"], json!(symbol));
    }
}

#[test]
fn dotted_parent_fields() {
    assert_eq!(
        ViewExpressionParser::parse("parent.state == 'done'"),
        Ok(ViewExpression::Comparison {
            operator: ComparisonOperator::Equal,
            left: Box::new(ViewExpression::Field("parent.state".into())),
            right: Box::new(ViewExpression::Literal(ViewLiteral::Text("done".into()))),
        })
    );
}

#[test]
fn python_precedence() {
    assert_eq!(
        compile("a or b and not c == 1"),
        json!({
            "op": "or",
            "left": {"field": "a"},
            "right": {"op": "and", "left": {"field": "b"}, "right": {"op": "not", "operand": {"op": "==", "left": {"field": "c"}, "right": {"value": 1}}}}
        })
    );
    assert_eq!(
        compile("(a or b) and c"),
        json!({"op": "and", "left": {"op": "or", "left": {"field": "a"}, "right": {"field": "b"}}, "right": {"field": "c"}})
    );
    assert_eq!(compile("a and b and c")["left"]["op"], json!("and"));
}

#[test]
fn unsafe_or_unsupported_expressions_are_rejected() {
    for expression in [
        "",
        "len(order_line)",
        "context.get('x')",
        "'draft'.upper()",
        "amount + 1",
        "a * b",
        "a = 1",
        "lines[0]",
        "__import__('os')",
        "1 < a < 3",
        "state in (a, b)",
        "state in [a]",
        "a.",
        "a..b",
        "not",
        "(a",
        "'open",
        "a b",
        "1abc",
        "-a",
        "lambda: 1",
        "a if b else c",
    ] {
        assert!(
            matches!(
                ViewExpressionParser::parse(expression),
                Err(ViewError::InvalidExpression { .. })
            ),
            "{expression} should be rejected"
        );
    }
}

#[test]
fn compile_arch_rewrites_expression_attributes_only() {
    let arch = XmlDocumentParser::parse(
        r#"<form>
            <field name="partner_id" readonly="state not in ('draft', 'sent')" string="Customer"/>
            <field name="order_line">
                <list><field name="discount" column_invisible="not parent.show_discount" required="1"/></list>
            </field>
            <button name="action_confirm" invisible="state != 'draft'"/>
        </form>"#,
    )
    .expect("valid xml");
    let compiled = ViewExpressionCompiler::compile_arch(&arch).expect("compiled");
    let json_of = |path: &[usize], name: &str| -> Value {
        serde_json::from_str(
            compiled
                .element_at(path)
                .and_then(|element| element.attribute(name))
                .expect("attribute"),
        )
        .expect("json")
    };
    assert_eq!(json_of(&[0], "readonly")["op"], json!("not in"));
    assert_eq!(
        compiled
            .element_at(&[0])
            .and_then(|field| field.attribute("string")),
        Some("Customer")
    );
    assert_eq!(
        json_of(&[1, 0, 0], "column_invisible"),
        json!({"op": "not", "operand": {"field": "parent.show_discount"}})
    );
    assert_eq!(json_of(&[1, 0, 0], "required"), json!({"value": 1}));
    assert_eq!(
        json_of(&[2], "invisible"),
        json!({"op": "!=", "left": {"field": "state"}, "right": {"value": "draft"}})
    );
}

#[test]
fn compile_arch_reports_invalid_expressions() {
    let arch = XmlDocumentParser::parse(r#"<form><field name="a" invisible="len(b)"/></form>"#)
        .expect("valid xml");
    assert!(matches!(
        ViewExpressionCompiler::compile_arch(&arch),
        Err(ViewError::InvalidExpression { .. })
    ));
}

#[test]
fn dicts_map_text_keys_to_expressions() {
    assert_eq!(
        compile("{'password': password, 'active': True,}"),
        json!({"dict": {"password": {"field": "password"}, "active": {"value": true}}})
    );
    assert!(ViewExpressionParser::parse("{password: 1}").is_err());
}

#[test]
fn compile_arch_keeps_only_the_dict_contexts_of_buttons_and_fields() {
    let arch = XmlDocumentParser::parse(
        r#"<form>
            <button name="run_check" type="object" context="{'password': password}"/>
            <button name="other" type="object" context="dict(a=1)"/>
            <field name="child_ids" context="{'default_is_company': False, 'default_name': name}"/>
            <field name="parent_id" context="dict(a=1)"/>
        </form>"#,
    )
    .expect("valid xml");
    let compiled = ViewExpressionCompiler::compile_arch(&arch).expect("compiled");
    let context = |path: &[usize]| {
        compiled
            .element_at(path)
            .and_then(|element| element.attribute("context"))
            .map(str::to_owned)
    };
    assert_eq!(
        serde_json::from_str::<Value>(&context(&[0]).expect("compiled context")).unwrap(),
        json!({"dict": {"password": {"field": "password"}}})
    );
    assert_eq!(context(&[1]), None, "not a dict: dropped");
    assert_eq!(
        serde_json::from_str::<Value>(&context(&[2]).expect("compiled context")).unwrap(),
        json!({"dict": {"default_is_company": {"value": false}, "default_name": {"field": "name"}}}),
        "a field's dict compiles too"
    );
    assert_eq!(context(&[3]), None, "not a dict: dropped");
}

#[test]
fn compile_arch_compiles_decorations() {
    let arch = XmlDocumentParser::parse(
        r#"<list decoration-muted="(not active)"><field name="name" decoration-danger="state == 'late'"/></list>"#,
    )
    .expect("valid xml");
    let compiled = ViewExpressionCompiler::compile_arch(&arch).expect("compiled");
    let muted: Value =
        serde_json::from_str(compiled.attribute("decoration-muted").expect("attribute")).unwrap();
    assert_eq!(muted, json!({"op": "not", "operand": {"field": "active"}}));
    assert_eq!(
        compiled
            .element_at(&[0])
            .and_then(|field| field.attribute("decoration-danger"))
            .map(|value| serde_json::from_str::<Value>(value).unwrap()["op"].clone()),
        Some(json!("=="))
    );
}
