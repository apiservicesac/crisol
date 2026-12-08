use std::sync::Arc;
use std::time::Duration;

use crate::support::TestDatabase;
use crisol_core::{
    ContentHash, CrisolError, Domain, DomainParser, FieldDefinition, FieldValues, ModelDefinition,
    ModuleManifest, Value,
};
use crisol_orm::{
    AttachmentGarbageCollector, AttachmentStore, DiskAttachmentStore, Module, OrmError,
    RegistryBuilder, SearchOptions,
};
use serde_json::json;

/// A 1×1 PNG.
const PIXEL_PNG: &[u8] = b"\x89\x50\x4e\x47\x0d\x0a\x1a\x0a\x00\x00\x00\x0d\x49\x48\x44\x52\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89\x00\x00\x00\x0d\x49\x44\x41\x54\x78\xda\x63\xfc\xcf\xc0\x50\x0f\x00\x04\x85\x01\x80\x84\xa9\x8c\x21\x00\x00\x00\x00\x49\x45\x4e\x44\xae\x42\x60\x82";

struct DocumentModule;

impl Module for DocumentModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("document", "1.0.0", "Documents")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(attachment_model());
        registry.model(
            ModelDefinition::new("document.file", "Document")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::binary("content"))
                .field(FieldDefinition::image("logo").max_bytes(100)),
        );
    }
}

/// The columns `FieldAttachments` writes; base declares the full model.
fn attachment_model() -> ModelDefinition {
    ModelDefinition::new("ir.attachment", "Attachment")
        .field(FieldDefinition::char("name"))
        .field(FieldDefinition::char("res_model"))
        .field(FieldDefinition::char("res_field"))
        .field(FieldDefinition::integer("res_id"))
        .field(FieldDefinition::char("type"))
        .field(FieldDefinition::char("checksum"))
        .field(FieldDefinition::integer("file_size"))
        .field(FieldDefinition::char("mimetype"))
}

struct LooseModule;

impl Module for LooseModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("loose", "1.0.0", "Binary field without ir.attachment")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("loose.file", "File").field(FieldDefinition::binary("data")),
        );
    }
}

fn store(name: &str) -> Arc<DiskAttachmentStore> {
    let directory = std::env::temp_dir().join(format!("crisol_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    Arc::new(DiskAttachmentStore::new(directory))
}

#[tokio::test]
async fn the_disk_store_is_content_addressed() {
    let store = store("orm2_disk_store");
    let reference = store.store(b"hello").await.unwrap();
    assert_eq!(
        reference,
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
    );
    assert_eq!(store.store(b"hello").await.unwrap(), reference);
    assert!(store.directory().join("2c").join(&reference).is_file());
    assert_eq!(store.load(&reference).await.unwrap(), b"hello");
    assert!(store.load("../../etc/passwd").await.is_err());
    assert!(ContentHash::is_valid(&reference));
    assert!(!ContentHash::is_valid("2CF24DBA"));
}

#[tokio::test]
async fn binary_fields_keep_a_reference_and_the_content_in_the_store() {
    let database =
        TestDatabase::synchronized("orm2_binary", &[&DocumentModule], &["document"]).await;
    let store = store("orm2_binary");
    let mut environment = database
        .environment()
        .await
        .with_services(|services| services.with_attachment_store(store.clone()));
    let files = environment
        .create(
            "document.file",
            vec![
                FieldValues::new()
                    .with("name", "Contract")
                    .with("content", b"%PDF-1.7 contract".to_vec())
                    .with("logo", PIXEL_PNG.to_vec()),
                FieldValues::new().with("name", "Empty"),
            ],
        )
        .await
        .unwrap();
    let rows = files
        .read(&mut environment, &["content", "logo"])
        .await
        .unwrap();
    let Some(Value::Text(reference)) = rows[0].get("content") else {
        panic!("content holds a reference");
    };
    assert_eq!(reference, &ContentHash::of(b"%PDF-1.7 contract"));
    assert_eq!(store.load(reference).await.unwrap(), b"%PDF-1.7 contract");
    assert_eq!(rows[1].get("content"), Some(&Value::Null));

    let with_content = DomainParser::parse(&json!([["content", "!=", false]])).unwrap();
    let found = environment
        .search("document.file", &with_content, &SearchOptions::new())
        .await
        .unwrap();
    assert_eq!(found.ids(), &files.ids()[..1]);
    let by_value = DomainParser::parse(&json!([["content", "=", "abc"]])).unwrap();
    assert!(
        environment
            .search("document.file", &by_value, &SearchOptions::new())
            .await
            .is_err()
    );

    let copy = environment
        .create(
            "document.file",
            vec![
                FieldValues::new()
                    .with("name", "Copy")
                    .with("content", reference.as_str()),
            ],
        )
        .await
        .unwrap();
    let row = &copy.read(&mut environment, &["content"]).await.unwrap()[0];
    assert_eq!(row.get("content"), Some(&Value::Text(reference.clone())));
}

#[tokio::test]
async fn binary_fields_live_in_attachments_linked_by_res_field() {
    let database =
        TestDatabase::synchronized("orm2_binary_attachments", &[&DocumentModule], &["document"])
            .await;
    let mut environment = database
        .environment()
        .await
        .with_services(|services| services.with_attachment_store(store("orm2_binary_attachments")));
    let files = environment
        .create(
            "document.file",
            vec![
                FieldValues::new()
                    .with("name", "A")
                    .with("content", b"%PDF-1.7 a".to_vec()),
                FieldValues::new()
                    .with("name", "B")
                    .with("content", b"%PDF-1.7 a".to_vec()),
            ],
        )
        .await
        .unwrap();
    let attachments = environment
        .search_read(
            "ir.attachment",
            &Domain::all(),
            &[
                "name",
                "res_model",
                "res_field",
                "res_id",
                "type",
                "checksum",
                "file_size",
                "mimetype",
            ],
            &SearchOptions::new().order("res_id"),
        )
        .await
        .unwrap();
    assert_eq!(attachments.len(), 2);
    assert_eq!(
        attachments[0].get("res_model"),
        Some(&Value::from("document.file"))
    );
    assert_eq!(
        attachments[0].get("res_field"),
        Some(&Value::from("content"))
    );
    assert_eq!(attachments[0].get("name"), Some(&Value::from("content")));
    assert_eq!(
        attachments[0].get("res_id"),
        Some(&Value::Integer(files.ids()[0]))
    );
    assert_eq!(attachments[0].get("type"), Some(&Value::from("binary")));
    assert_eq!(attachments[0].get("file_size"), Some(&Value::Integer(10)));
    assert_eq!(
        attachments[0].get("mimetype"),
        Some(&Value::from("application/pdf"))
    );
    assert_eq!(
        attachments[0].get("checksum"),
        attachments[1].get("checksum")
    );

    let first = environment.browse("document.file", vec![files.ids()[0]]);
    first
        .write(
            &mut environment,
            FieldValues::new().with("content", Value::Null),
        )
        .await
        .unwrap();
    let empty = DomainParser::parse(&json!([["content", "=", false]])).unwrap();
    let found = environment
        .search("document.file", &empty, &SearchOptions::new())
        .await
        .unwrap();
    assert_eq!(found.ids(), &files.ids()[..1]);
    assert_eq!(
        environment
            .search_count("ir.attachment", &Domain::all())
            .await
            .unwrap(),
        1
    );

    let reference = ContentHash::of(b"%PDF-1.7 a");
    files
        .write(
            &mut environment,
            FieldValues::new().with("content", reference.as_str()),
        )
        .await
        .unwrap();
    assert_eq!(
        environment
            .search_count("ir.attachment", &Domain::all())
            .await
            .unwrap(),
        2
    );
    let missing = ContentHash::of(b"never stored");
    assert!(
        first
            .write(
                &mut environment,
                FieldValues::new().with("content", missing.as_str())
            )
            .await
            .is_err()
    );
}

#[tokio::test]
async fn deleting_records_deletes_their_attachments() {
    let database =
        TestDatabase::synchronized("orm2_binary_unlink", &[&DocumentModule], &["document"]).await;
    let mut environment = database
        .environment()
        .await
        .with_services(|services| services.with_attachment_store(store("orm2_binary_unlink")));
    let files = environment
        .create(
            "document.file",
            vec![FieldValues::new().with("content", b"hello".to_vec())],
        )
        .await
        .unwrap();
    files.unlink(&mut environment).await.unwrap();
    assert_eq!(
        environment
            .search_count("ir.attachment", &Domain::all())
            .await
            .unwrap(),
        0
    );
}

#[test]
fn binary_fields_need_the_attachment_model() {
    let Err(error) = RegistryBuilder::build(&[&LooseModule], &["loose".to_owned()]) else {
        panic!("a binary field without ir.attachment is refused");
    };
    assert!(error.to_string().contains("ir.attachment"), "{error}");
}

#[tokio::test]
async fn images_respect_their_size_limit() {
    let database =
        TestDatabase::synchronized("orm2_image_size", &[&DocumentModule], &["document"]).await;
    let mut environment = database
        .environment()
        .await
        .with_services(|services| services.with_attachment_store(store("orm2_image_size")));
    let error = environment
        .create(
            "document.file",
            vec![FieldValues::new().with("logo", vec![0u8; 101])],
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        OrmError::Core(CrisolError::Validation(message)) if message.contains("up to 100 bytes")
    ));
}

#[tokio::test]
async fn without_a_store_binary_writes_fail() {
    let database =
        TestDatabase::synchronized("orm2_binary_no_store", &[&DocumentModule], &["document"]).await;
    let mut environment = database.environment().await;
    let error = environment
        .create(
            "document.file",
            vec![FieldValues::new().with("content", b"x".to_vec())],
        )
        .await
        .unwrap_err();
    assert!(matches!(error, OrmError::Attachment(_)));
}

#[test]
fn api_json_takes_base64_or_a_reference() {
    let kind = crisol_core::FieldKind::Binary;
    assert_eq!(
        Value::from_json(&kind, &json!("aGVsbG8=")).unwrap(),
        Value::Bytes(b"hello".to_vec())
    );
    let reference = ContentHash::of(b"hello");
    assert_eq!(
        Value::from_json(&kind, &json!(reference)).unwrap(),
        Value::Text(reference)
    );
    assert_eq!(Value::Bytes(b"hello".to_vec()).to_json(), json!("aGVsbG8="));
}

#[tokio::test]
async fn garbage_collection_deletes_unreferenced_contents_only() {
    let database =
        TestDatabase::synchronized("orm2_binary_gc", &[&DocumentModule], &["document"]).await;
    let store = store("orm2_binary_gc");
    let mut environment = database
        .environment()
        .await
        .with_services(|services| services.with_attachment_store(store.clone()));
    let files = environment
        .create(
            "document.file",
            vec![FieldValues::new().with("content", b"first".to_vec())],
        )
        .await
        .unwrap();
    files
        .write(
            &mut environment,
            FieldValues::new().with("content", b"second".to_vec()),
        )
        .await
        .unwrap();
    let orphan = store.store(b"never linked").await.unwrap();
    std::fs::write(store.directory().join("notes.txt"), b"not a content").unwrap();

    let kept = AttachmentGarbageCollector::collect(
        &mut environment,
        store.as_ref(),
        AttachmentGarbageCollector::DEFAULT_GRACE,
    )
    .await
    .unwrap();
    assert_eq!(kept, 0);
    let removed =
        AttachmentGarbageCollector::collect(&mut environment, store.as_ref(), Duration::ZERO)
            .await
            .unwrap();
    assert_eq!(removed, 2);
    assert!(store.load(&orphan).await.is_err());
    assert!(store.load(&ContentHash::of(b"first")).await.is_err());
    assert_eq!(
        store.load(&ContentHash::of(b"second")).await.unwrap(),
        b"second"
    );
    assert!(store.directory().join("notes.txt").is_file());
}
