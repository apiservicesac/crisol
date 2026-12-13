use crisol_module_base::services::{
    ActionResponse, DisplayNotification, UrlResponse, UrlTarget, WindowResponse,
};
use serde_json::json;

#[test]
fn responses_serialize_to_the_client_protocol() {
    assert_eq!(
        ActionResponse::CloseWindow.to_json(),
        json!({ "type": "ir.actions.act_window_close" })
    );
    assert_eq!(
        ActionResponse::Reload.to_json(),
        json!({ "type": "ir.actions.client", "tag": "reload" })
    );
    assert_eq!(
        ActionResponse::Notification(DisplayNotification::warning("Careful")).to_json(),
        json!({
            "type": "ir.actions.client",
            "tag": "display_notification",
            "params": { "type": "warning", "message": "Careful", "sticky": false },
        })
    );
}

#[test]
fn a_window_names_only_what_it_was_given() {
    assert_eq!(
        WindowResponse::dialog("test.partner").to_json(),
        json!({
            "type": "ir.actions.act_window",
            "res_model": "test.partner",
            "target": "new",
            "views": [[false, "form"]],
        })
    );
    assert_eq!(
        WindowResponse::current("test.company")
            .name("My Company")
            .record(Some(3))
            .view("test.company_form")
            .context(json!({ "dialog_size": "medium" }))
            .to_json(),
        json!({
            "type": "ir.actions.act_window",
            "res_model": "test.company",
            "res_id": 3,
            "name": "My Company",
            "target": "current",
            "views": [["test.company_form", "form"]],
            "context": { "dialog_size": "medium" },
        })
    );
}

#[test]
fn url_actions_carry_the_link_and_how_to_open_it() {
    assert_eq!(
        ActionResponse::Url(UrlResponse::new(
            "/reports/jobs/7/content",
            UrlTarget::Download
        ))
        .to_json(),
        json!({ "type": "ir.actions.act_url", "url": "/reports/jobs/7/content", "target": "download" })
    );
    assert_eq!(UrlTarget::parse("self"), UrlTarget::ThisWindow);
    assert_eq!(UrlTarget::parse("anything"), UrlTarget::NewWindow);
}
