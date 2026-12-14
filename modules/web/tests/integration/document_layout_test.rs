use crisol_core::{FieldValues, Value};

use crate::support::WebFixture;

#[tokio::test]
async fn the_wizard_previews_the_layout_and_saves_it_to_the_company() {
    let fixture = WebFixture::create("web_document_layout").await;
    let mut environment = fixture.environment().await;
    let opened = environment
        .onchange("base.document.layout", FieldValues::new(), None)
        .await
        .unwrap();
    assert_eq!(opened.get("company_id"), Some(&Value::Integer(1)));
    let light = WebFixture::reference(&mut environment, "web.report_layout_standard").await;
    assert_eq!(opened.get("report_layout_id"), Some(&Value::Integer(light)));
    let preview = opened.get("preview").and_then(Value::as_text).unwrap();
    assert!(preview.contains("Invoice INV/2026/00001"), "{preview}");
    assert!(preview.contains("o_report_layout_standard"), "{preview}");

    let bold = WebFixture::reference(&mut environment, "web.report_layout_bold").await;
    let bold_view = WebFixture::reference(&mut environment, "web.external_layout_bold").await;
    let mut form = opened.clone();
    form.insert("report_layout_id", Value::Integer(bold));
    form.insert("primary_color", Value::from("#123456"));
    let changed = environment
        .onchange(
            "base.document.layout",
            form.clone(),
            Some("report_layout_id"),
        )
        .await
        .unwrap();
    assert_eq!(
        changed.get("external_report_layout_id"),
        Some(&Value::Integer(bold_view))
    );
    let preview = changed.get("preview").and_then(Value::as_text).unwrap();
    assert!(preview.contains("o_report_layout_bold"), "{preview}");
    assert!(preview.contains("#123456"), "{preview}");
    let company = environment
        .browse("res.company", vec![1])
        .read(
            &mut environment,
            &["external_report_layout_id", "primary_color"],
        )
        .await
        .unwrap();
    assert_eq!(
        company[0].get("primary_color"),
        Some(&Value::Null),
        "only previewed"
    );

    environment
        .create(
            "base.document.layout",
            vec![
                FieldValues::new()
                    .with("company_id", 1)
                    .with("report_layout_id", bold)
                    .with("external_report_layout_id", bold_view)
                    .with("primary_color", "#123456"),
            ],
        )
        .await
        .unwrap();
    let company = environment
        .browse("res.company", vec![1])
        .read(
            &mut environment,
            &["external_report_layout_id", "primary_color"],
        )
        .await
        .unwrap();
    assert_eq!(
        company[0].get("external_report_layout_id"),
        Some(&Value::Integer(bold_view))
    );
    assert_eq!(
        company[0].get("primary_color"),
        Some(&Value::from("#123456"))
    );
}

#[tokio::test]
async fn a_new_logo_brings_its_colors_and_they_can_be_restored() {
    let fixture = WebFixture::create("web_document_layout_logo").await;
    let filestore =
        std::env::temp_dir().join(format!("crisol-web-layout-logo-{}", std::process::id()));
    let mut environment = fixture.environment().await.with_services(|services| {
        services.with_attachment_store(std::sync::Arc::new(crisol_orm::DiskAttachmentStore::new(
            &filestore,
        )))
    });
    let opened = environment
        .onchange("base.document.layout", FieldValues::new(), None)
        .await
        .unwrap();
    let mut logo = image::RgbaImage::from_pixel(50, 50, image::Rgba([255, 255, 255, 255]));
    for (x, _, pixel) in logo.enumerate_pixels_mut() {
        if x < 25 {
            *pixel = image::Rgba([0x1f, 0x6f, 0x5c, 255]);
        } else if x < 40 {
            *pixel = image::Rgba([0xf2, 0xa9, 0x00, 255]);
        }
    }
    let mut png = std::io::Cursor::new(Vec::new());
    logo.write_to(&mut png, image::ImageFormat::Png).unwrap();
    let png = png.into_inner();
    let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &png);

    let mut form = opened.clone();
    form.insert("logo", Value::from(encoded.as_str()));
    let changed = environment
        .onchange("base.document.layout", form.clone(), Some("logo"))
        .await
        .unwrap();
    assert_eq!(
        changed.get("primary_color"),
        Some(&Value::from("#1f6f5c")),
        "{changed:?}"
    );
    assert_eq!(
        changed.get("secondary_color"),
        Some(&Value::from("#f2a900"))
    );
    assert_eq!(
        changed.get("logo_primary_color"),
        Some(&Value::from("#1f6f5c"))
    );
    assert_ne!(changed.get("custom_colors"), Some(&Value::Boolean(true)));

    let mut form = changed.clone();
    form.insert("primary_color", Value::from("#000000"));
    let customized = environment
        .onchange("base.document.layout", form, Some("primary_color"))
        .await
        .unwrap();
    assert_eq!(customized.get("custom_colors"), Some(&Value::Boolean(true)));

    environment
        .browse("res.company", vec![1])
        .write(
            &mut environment,
            FieldValues::new()
                .with("logo", Value::Bytes(png))
                .with("primary_color", "#000000")
                .with("secondary_color", "#000000"),
        )
        .await
        .unwrap();
    let reopened = environment
        .onchange("base.document.layout", FieldValues::new(), None)
        .await
        .unwrap();
    assert_eq!(
        reopened.get("logo_primary_color"),
        Some(&Value::from("#1f6f5c")),
        "{reopened:?}"
    );
    assert_eq!(reopened.get("custom_colors"), Some(&Value::Boolean(true)));
}
