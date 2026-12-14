use crisol_core::{FieldValues, Value};
use serde_json::json;

use crate::support::MailFixture;

#[tokio::test]
async fn chatter_changes_reach_the_record_inbox_and_activity_channels() {
    let fixture = MailFixture::create("mail_bus_notifications").await;
    let mut environment = fixture.superuser().await;
    let customer = fixture.partner(&mut environment, "Andina Textiles").await;
    let (ana, ana_partner) = fixture.user(&mut environment, "ana", "inbox").await;
    environment
        .browse("res.partner", vec![customer])
        .call(
            &mut environment,
            "message_post",
            json!({ "body": "<p>Hola Ana</p>", "subtype_xmlid": "mail.mt_comment", "partner_ids": [ana_partner] }),
        )
        .await
        .unwrap();
    let types = fixture
        .search(&mut environment, "mail.activity.type", json!([]), &["id"])
        .await;
    environment
        .create(
            "mail.activity",
            vec![
                FieldValues::new()
                    .with("res_model", "res.partner")
                    .with("res_id", customer)
                    .with(
                        "activity_type_id",
                        types[0].get("id").and_then(Value::as_integer).unwrap(),
                    )
                    .with("user_id", ana),
            ],
        )
        .await
        .unwrap();
    let channels: Vec<String> = fixture
        .search(&mut environment, "bus.bus", json!([]), &["channel"])
        .await
        .iter()
        .filter_map(|row| {
            row.get("channel")
                .and_then(Value::as_text)
                .map(str::to_owned)
        })
        .collect();
    assert!(
        channels.contains(&format!("record:res.partner:{customer}")),
        "{channels:?}"
    );
    assert!(
        channels.contains(&format!("res.partner:{ana_partner}")),
        "{channels:?}"
    );
    assert!(
        channels.contains(&format!("res.users:{ana}")),
        "{channels:?}"
    );
}
