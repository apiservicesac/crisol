use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use crisol_core::FieldValues;
use crisol_hooks::{ModuleRoute, RouteRequest, RouteResponse};
use crisol_module_web::routes::CompanyBrandRoute;
use crisol_orm::DiskAttachmentStore;
use serde_json::json;

use crate::support::WebFixture;

const LOGO: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

#[tokio::test]
async fn the_company_brand_names_the_main_company_and_gives_its_logo() {
    let fixture = WebFixture::create("web_company_brand").await;
    let filestore = std::env::temp_dir().join(format!("crisol-web-brand-{}", std::process::id()));
    let mut environment = fixture.environment().await.with_services(|services| {
        services.with_attachment_store(Arc::new(DiskAttachmentStore::new(&filestore)))
    });
    let request = RouteRequest::default();

    let without_logo = CompanyBrandRoute
        .handle(&mut environment, &request)
        .await
        .unwrap();
    assert_eq!(
        without_logo,
        RouteResponse::Json(json!({ "name": "My Company", "logo": null }))
    );

    environment
        .browse("res.company", vec![1])
        .write(
            &mut environment,
            FieldValues::new().with("logo", STANDARD.decode(LOGO).unwrap()),
        )
        .await
        .unwrap();
    let RouteResponse::Json(brand) = CompanyBrandRoute
        .handle(&mut environment, &request)
        .await
        .unwrap()
    else {
        panic!("the brand answers JSON");
    };
    let logo = brand["logo"].as_str().unwrap();
    assert!(logo.starts_with("data:image/png;base64,"), "{logo}");
    assert_eq!(brand["name"], "My Company");
}
