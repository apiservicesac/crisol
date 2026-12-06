mod support;

use crisol_core::{
    DomainParser, FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Value,
};
use crisol_orm::{HtmlSanitizer, Module, RegistryBuilder, SearchOptions};
use serde_json::json;
use support::TestDatabase;

struct NoteModule;

impl Module for NoteModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("note", "1.0.0", "Notes")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("note.note", "Note")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::html("body")),
        );
    }
}

#[test]
fn the_allow_list_keeps_formatting_and_drops_active_content() {
    let sanitizer = HtmlSanitizer::new();
    assert_eq!(
        sanitizer.sanitize("<p>Hello <b>team</b><script>alert(1)</script></p>"),
        "<p>Hello <b>team</b></p>"
    );
    assert_eq!(
        sanitizer.sanitize(r#"<a href="javascript:alert(1)" onclick="x()">x</a>"#),
        r#"<a rel="noopener noreferrer">x</a>"#
    );
    assert_eq!(
        sanitizer.sanitize(r#"<a href="https://crisol.dev" target="_blank">site</a>"#),
        r#"<a href="https://crisol.dev" target="_blank" rel="noopener noreferrer">site</a>"#
    );
    assert_eq!(
        sanitizer.sanitize(r#"<span style="color: red; position: fixed">red</span>"#),
        r#"<span style="color:red">red</span>"#
    );
    assert_eq!(
        sanitizer.sanitize("<svg><circle/></svg><iframe src=x></iframe><!-- c -->ok"),
        "ok"
    );
    assert_eq!(
        sanitizer.sanitize(r#"<img src="https://crisol.dev/a.png" onerror="x()">"#),
        r#"<img src="https://crisol.dev/a.png">"#
    );
}

#[tokio::test]
async fn html_fields_are_sanitized_on_create_and_write() {
    let database = TestDatabase::synchronized("orm2_html", &[&NoteModule], &["note"]).await;
    let mut environment = database.environment().await;
    let notes = environment
        .create(
            "note.note",
            vec![
                FieldValues::new()
                    .with("name", "Welcome")
                    .with("body", "<p onclick=\"x()\">Hi<script>alert(1)</script></p>"),
            ],
        )
        .await
        .unwrap();
    let row = &notes.read(&mut environment, &["body"]).await.unwrap()[0];
    assert_eq!(row.get("body"), Some(&Value::from("<p>Hi</p>")));

    notes
        .write(
            &mut environment,
            FieldValues::new().with(
                "body",
                "<h2>Agenda</h2><style>p{}</style><ul><li>One</li></ul>",
            ),
        )
        .await
        .unwrap();
    let row = &notes.read(&mut environment, &["body"]).await.unwrap()[0];
    assert_eq!(
        row.get("body"),
        Some(&Value::from("<h2>Agenda</h2><ul><li>One</li></ul>"))
    );

    let domain = DomainParser::parse(&json!([["body", "ilike", "agenda"]])).unwrap();
    let found = environment
        .search("note.note", &domain, &SearchOptions::new())
        .await
        .unwrap();
    assert_eq!(found.ids(), notes.ids());
}
