use crisol_qweb::{InlineTemplate, QwebRecords, QwebScope, QwebValue};

use crate::support::FakeContext;

#[tokio::test]
async fn inline_templates_insert_values_with_defaults() {
    let mut context = FakeContext::new().record(
        "res.users",
        7,
        vec![
            ("name", QwebValue::from("Ana <Admin>")),
            ("email", QwebValue::Boolean(false)),
        ],
    );
    let scope = QwebScope::new().with(
        "object",
        QwebValue::Records(QwebRecords::new("res.users", vec![7])),
    );
    let template =
        InlineTemplate::parse("Hello {{ object.name }} <{{ object.email || 'no email' }}>")
            .unwrap();
    assert_eq!(
        template.render(&scope, &mut context).await.unwrap(),
        "Hello Ana <Admin> <no email>"
    );
    assert!(InlineTemplate::parse("{{ object.name").is_err());
}
