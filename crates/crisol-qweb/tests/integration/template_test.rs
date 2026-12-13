use crisol_qweb::{QwebError, QwebRecords, QwebRenderer, QwebScope, QwebValue, TemplateCompiler};
use crisol_views::XmlDocumentParser;

use crate::support::FakeContext;

async fn render(context: &mut FakeContext, name: &str, scope: QwebScope) -> String {
    QwebRenderer::render_named(name, scope, context)
        .await
        .unwrap()
}

#[tokio::test]
async fn out_escapes_text_but_not_markup_and_falls_back_to_content() {
    let mut context = FakeContext::new().template(
        "test.out",
        r#"<t t-name="test.out"><p t-out="text"/> <p t-out="html"/> <p t-out="nothing">Default</p> <p t-out="zero">Default</p></t>"#,
    );
    let scope = QwebScope::new()
        .with("text", QwebValue::from("<b>&</b>"))
        .with("html", QwebValue::markup("<b>ok</b>"))
        .with("nothing", QwebValue::Boolean(false))
        .with("zero", QwebValue::Integer(0));
    assert_eq!(
        render(&mut context, "test.out", scope).await,
        "<p>&lt;b&gt;&amp;&lt;/b&gt;</p> <p><b>ok</b></p> <p>Default</p> <p>0</p>"
    );
}

#[tokio::test]
async fn conditions_chain_with_elif_and_else() {
    let mut context = FakeContext::new().template(
        "test.if",
        r#"<t t-name="test.if"><t t-foreach="[1, 2, 3]" t-as="n"><b t-if="n == 1">one</b>
            <i t-elif="n == 2">two</i>
            <u t-else="">many</u></t></t>"#,
    );
    assert_eq!(
        render(&mut context, "test.if", QwebScope::new()).await,
        "<b>one</b><i>two</i><u>many</u>"
    );
}

#[tokio::test]
async fn loops_give_their_variables() {
    let mut context = FakeContext::new().template(
        "test.loop",
        r#"<t t-name="test.loop"><li t-foreach="items" t-as="item" t-att-class="item_parity" t-if="item != 'skip'"><t t-out="item_index"/>/<t t-out="item_size"/>:<t t-out="item"/><t t-if="item_last">.</t></li><t t-foreach="{'a': 1}" t-as="key"><t t-out="key"/>=<t t-out="key_value"/></t><t t-foreach="2" t-as="i"><t t-out="i"/></t></t>"#,
    );
    let scope = QwebScope::new().with(
        "items",
        QwebValue::list(vec![
            QwebValue::from("x"),
            QwebValue::from("skip"),
            QwebValue::from("y"),
        ]),
    );
    assert_eq!(
        render(&mut context, "test.loop", scope).await,
        r#"<li class="even">0/3:x</li><li class="even">2/3:y.</li>a=101"#
    );
}

#[tokio::test]
async fn set_takes_values_format_strings_and_bodies() {
    let mut context = FakeContext::new().template(
        "test.set",
        r#"<t t-name="test.set"><t t-set="name" t-value="'Ana'"/><t t-set="greeting" t-valuef="Hi {{ name }}!"/><t t-set="block"><b t-out="greeting"/></t><div t-out="block"/></t>"#,
    );
    assert_eq!(
        render(&mut context, "test.set", QwebScope::new()).await,
        "<div><b>Hi Ana!</b></div>"
    );
}

#[tokio::test]
async fn attributes_are_dynamic_escaped_and_dropped_when_false() {
    let mut context = FakeContext::new().template(
        "test.attributes",
        r#"<t t-name="test.attributes"><a class="link" href="/a" t-att-href="url" t-attf-title="Go to {{ name }}" t-att-hidden="False" t-att="{'data-id': 5}"/><br/><img src="x.png"/></t>"#,
    );
    let scope = QwebScope::new()
        .with("url", QwebValue::from("/b?x=1&y=\"2\""))
        .with("name", QwebValue::from("<home>"));
    assert_eq!(
        render(&mut context, "test.attributes", scope).await,
        r#"<a class="link" href="/b?x=1&amp;y=&quot;2&quot;" title="Go to &lt;home&gt;" data-id="5"></a><br/><img src="x.png"/>"#
    );
}

#[tokio::test]
async fn calls_pass_content_as_zero_and_arguments() {
    let mut context = FakeContext::new()
        .template(
            "test.layout",
            r#"<t t-name="test.layout"><div class="header" t-out="title"/><address t-out="address"/><main><t t-out="0"/></main><t t-set="leaked" t-value="1"/></t>"#,
        )
        .template(
            "test.page",
            r#"<t t-name="test.page"><t t-call="test.layout" title="'Invoice ' + number"><t t-set="address">Lima</t><p>Body <t t-out="number"/></p></t><t t-out="leaked">not leaked</t><t t-out="address">not set here</t></t>"#,
        );
    let scope = QwebScope::new().with("number", QwebValue::from("F001"));
    assert_eq!(
        render(&mut context, "test.page", scope).await,
        r#"<div class="header">Invoice F001</div><address>Lima</address><main><p>Body F001</p></main>not leakednot set here"#
    );
}

#[tokio::test]
async fn calls_switch_language_with_t_lang() {
    let mut context = FakeContext::new()
        .template("test.word", r#"<t t-name="test.word">Hello</t>"#)
        .translated_template("es_PE", "test.word", r#"<t t-name="test.word">Hola</t>"#)
        .template(
            "test.languages",
            r#"<t t-name="test.languages"><t t-call="test.word"/> <t t-call="test.word" t-lang="'es_PE'"/> <t t-call="test.word"/></t>"#,
        );
    assert_eq!(
        render(&mut context, "test.languages", QwebScope::new()).await,
        "Hello Hola Hello"
    );
}

#[tokio::test]
async fn fields_and_widgets_go_through_the_context() {
    let mut context = FakeContext::new()
        .record(
            "test.partner",
            1,
            vec![
                ("name", QwebValue::from("Ana & Co")),
                ("phone", QwebValue::Boolean(false)),
            ],
        )
        .template(
            "test.fields",
            r#"<t t-name="test.fields"><span t-field="doc.name"/> <span t-field="doc.phone">No phone</span> <span t-field="doc.name" t-options="{'widget': 'contact'}"/> <span t-out="5" t-options-widget="'monetary'"/></t>"#,
        );
    let scope = QwebScope::new().with(
        "doc",
        QwebValue::Records(QwebRecords::new("test.partner", vec![1])),
    );
    assert_eq!(
        render(&mut context, "test.fields", scope).await,
        "<span>Ana &amp; Co</span> <span>No phone</span> <span>[contact]Ana &amp; Co</span> <span>[monetary]5</span>"
    );
}

#[tokio::test]
async fn groups_hide_elements_from_other_users() {
    let mut context = FakeContext::new().group("base.group_user").template(
        "test.groups",
        r#"<t t-name="test.groups"><p groups="base.group_user">internal</p><p t-groups="base.group_system">admin</p></t>"#,
    );
    assert_eq!(
        render(&mut context, "test.groups", QwebScope::new()).await,
        "<p>internal</p>"
    );
}

#[tokio::test]
async fn removed_and_unknown_directives_are_refused() {
    for arch in [
        r#"<t t-name="x"><p t-esc="1"/></t>"#,
        r#"<t t-name="x"><p t-raw="1"/></t>"#,
        r#"<t t-name="x"><p t-cache="1"/></t>"#,
        r#"<t t-name="x"><p t-else=""/></t>"#,
        r#"<t t-name="x"><p t-foreach="[1]"/></t>"#,
    ] {
        let arch = XmlDocumentParser::parse(arch).unwrap();
        assert!(
            matches!(
                TemplateCompiler::compile("x", &arch),
                Err(QwebError::Template { .. })
            ),
            "{arch:?}"
        );
    }
}

#[tokio::test]
async fn rendering_errors_name_the_template_and_the_element() {
    let mut context = FakeContext::new().template(
        "test.broken",
        r#"<t t-name="test.broken"><div><span t-out="1 / 0"/></div></t>"#,
    );
    let error = QwebRenderer::render(
        &context.compiled("test.broken"),
        QwebScope::new(),
        &mut context,
    )
    .await
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        r#"template `test.broken`, <span t-out="1 / 0">: division by zero"#
    );
}

#[tokio::test]
async fn a_template_calling_itself_stops() {
    let mut context = FakeContext::new().template(
        "test.loop_call",
        r#"<t t-name="test.loop_call"><t t-call="test.loop_call"/></t>"#,
    );
    let error = QwebRenderer::render_named("test.loop_call", QwebScope::new(), &mut context)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("too deep"), "{error}");
}
