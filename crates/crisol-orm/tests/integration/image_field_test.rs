use std::io::Cursor;
use std::sync::Arc;

use crate::support::TestDatabase;
use crisol_core::{
    CrisolError, Domain, FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Value,
};
use crisol_orm::{
    AttachmentStore, DiskAttachmentStore, Module, OrmError, RegistryBuilder, SearchOptions,
};
use crisol_transport::ImageProcessor;
use image::{DynamicImage, ImageFormat, RgbImage};

struct GalleryModule;

impl Module for GalleryModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("gallery", "1.0.0", "Images")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("ir.attachment", "Attachment")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::char("res_model"))
                .field(FieldDefinition::char("res_field"))
                .field(FieldDefinition::integer("res_id"))
                .field(FieldDefinition::char("type"))
                .field(FieldDefinition::char("checksum"))
                .field(FieldDefinition::integer("file_size"))
                .field(FieldDefinition::char("mimetype")),
        );
        registry.model(
            ModelDefinition::new("gallery.item", "Item")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::image("image_1920").max_size(1920, 1920))
                .field(
                    FieldDefinition::image("image_256")
                        .max_size(256, 256)
                        .resized_from("image_1920"),
                )
                .field(
                    FieldDefinition::image("image_128")
                        .max_size(128, 128)
                        .resized_from("image_1920"),
                ),
        );
    }
}

struct BrokenModule;

impl Module for BrokenModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("broken", "1.0.0", "Resized from a text")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("broken.item", "Item")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::image("image_128").resized_from("name")),
        );
    }
}

fn jpeg(width: u32, height: u32) -> Vec<u8> {
    let image = DynamicImage::ImageRgb8(RgbImage::from_pixel(
        width,
        height,
        image::Rgb([10, 120, 200]),
    ));
    let mut output = Cursor::new(Vec::new());
    image.write_to(&mut output, ImageFormat::Jpeg).unwrap();
    output.into_inner()
}

async fn environment(
    database: &TestDatabase,
    name: &str,
) -> (crisol_orm::Environment, Arc<DiskAttachmentStore>) {
    let directory = std::env::temp_dir().join(format!("crisol_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    let store = Arc::new(DiskAttachmentStore::new(directory));
    let environment = database
        .environment()
        .await
        .with_services(|services| services.with_attachment_store(store.clone()));
    (environment, store)
}

async fn size_of(store: &DiskAttachmentStore, value: Option<&Value>) -> (u32, u32) {
    let Some(Value::Text(reference)) = value else {
        panic!("an image reference, got {value:?}");
    };
    let image = image::load_from_memory(&store.load(reference).await.unwrap()).unwrap();
    (image.width(), image.height())
}

#[tokio::test]
async fn writing_an_image_scales_it_and_its_resized_copies() {
    let database =
        TestDatabase::synchronized("orm2_image_resize", &[&GalleryModule], &["gallery"]).await;
    let (mut environment, store) = environment(&database, "orm2_image_resize").await;
    let items = environment
        .create(
            "gallery.item",
            vec![
                FieldValues::new()
                    .with("name", "Wide")
                    .with("image_1920", jpeg(2400, 1200)),
            ],
        )
        .await
        .unwrap();
    let row = &items
        .read(&mut environment, &["image_1920", "image_256", "image_128"])
        .await
        .unwrap()[0];
    assert_eq!(size_of(&store, row.get("image_1920")).await, (1920, 960));
    assert_eq!(size_of(&store, row.get("image_256")).await, (256, 128));
    assert_eq!(size_of(&store, row.get("image_128")).await, (128, 64));
    let mimetypes = environment
        .search_read(
            "ir.attachment",
            &Domain::all(),
            &["mimetype"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(mimetypes.len(), 3);
    assert!(
        mimetypes
            .iter()
            .all(|row| row.get("mimetype") == Some(&Value::from("image/jpeg")))
    );
}

#[tokio::test]
async fn small_images_are_never_enlarged_and_share_one_file() {
    let database =
        TestDatabase::synchronized("orm2_image_small", &[&GalleryModule], &["gallery"]).await;
    let (mut environment, store) = environment(&database, "orm2_image_small").await;
    let small = jpeg(100, 50);
    let items = environment
        .create(
            "gallery.item",
            vec![
                FieldValues::new()
                    .with("name", "Small")
                    .with("image_1920", small.clone()),
            ],
        )
        .await
        .unwrap();
    let row = &items
        .read(&mut environment, &["image_1920", "image_256", "image_128"])
        .await
        .unwrap()[0];
    assert_eq!(row.get("image_1920"), row.get("image_128"));
    assert_eq!(row.get("image_256"), row.get("image_128"));
    assert_eq!(size_of(&store, row.get("image_128")).await, (100, 50));
}

#[tokio::test]
async fn clearing_an_image_clears_its_copies() {
    let database =
        TestDatabase::synchronized("orm2_image_clear", &[&GalleryModule], &["gallery"]).await;
    let (mut environment, _) = environment(&database, "orm2_image_clear").await;
    let items = environment
        .create(
            "gallery.item",
            vec![FieldValues::new().with("image_1920", jpeg(300, 300))],
        )
        .await
        .unwrap();
    items
        .write(
            &mut environment,
            FieldValues::new().with("image_1920", Value::Null),
        )
        .await
        .unwrap();
    let row = &items
        .read(&mut environment, &["image_1920", "image_128"])
        .await
        .unwrap()[0];
    assert_eq!(row.get("image_1920"), Some(&Value::Null));
    assert_eq!(row.get("image_128"), Some(&Value::Null));
    assert_eq!(
        environment
            .search_count("ir.attachment", &Domain::all(), &SearchOptions::new())
            .await
            .unwrap(),
        0
    );
}

#[tokio::test]
async fn images_are_checked_and_copies_are_not_written() {
    let database =
        TestDatabase::synchronized("orm2_image_refused", &[&GalleryModule], &["gallery"]).await;
    let (mut environment, _) = environment(&database, "orm2_image_refused").await;
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)"/>"#.to_vec();
    let error = environment
        .create(
            "gallery.item",
            vec![FieldValues::new().with("image_1920", svg)],
        )
        .await
        .unwrap_err();
    assert!(matches!(
        &error,
        OrmError::Core(CrisolError::UserError(message)) if message == ImageProcessor::NOT_AN_IMAGE.source
    ));
    let error = environment
        .create(
            "gallery.item",
            vec![FieldValues::new().with("image_128", jpeg(10, 10))],
        )
        .await
        .unwrap_err();
    assert!(matches!(
        &error,
        OrmError::Core(CrisolError::Validation(message)) if message.contains("resized copy of `image_1920`")
    ));
}

#[test]
fn resized_images_need_an_image_source() {
    let Err(error) = RegistryBuilder::build(&[&BrokenModule], &["broken".to_owned()]) else {
        panic!("a resized image of a text is refused");
    };
    assert!(error.to_string().contains("resized image"), "{error}");
}
