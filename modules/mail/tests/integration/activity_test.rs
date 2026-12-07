use chrono::{Duration, Utc};
use crisol_core::{FieldValues, Value};
use serde_json::json;

use crate::support::MailFixture;

#[tokio::test]
async fn activities_have_states_notify_their_assignee_and_log_when_done() {
    let fixture = MailFixture::create("mail_activity_lifecycle").await;
    let mut admin = fixture.superuser().await;
    let (ana, _) = fixture.user(&mut admin, "ana", "inbox").await;
    let (bob, bob_partner) = fixture.user(&mut admin, "bob", "inbox").await;
    let partner = fixture.partner(&mut admin, "Azure").await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let call = fixture
        .reference(&mut environment, "mail.mail_activity_data_call")
        .await;
    let today = Utc::now().date_naive();
    let mut ids = Vec::new();
    for (offset, summary) in [(-2, "Late"), (0, "Now"), (3, "Later")] {
        ids.push(
            environment
                .create(
                    "mail.activity",
                    vec![
                        FieldValues::new()
                            .with("res_model", "res.partner")
                            .with("res_id", partner)
                            .with("activity_type_id", call)
                            .with("summary", summary)
                            .with("user_id", bob)
                            .with("date_deadline", Value::Date(today + Duration::days(offset))),
                    ],
                )
                .await
                .unwrap()
                .ids()[0],
        );
    }
    let states: Vec<Value> = environment
        .browse("mail.activity", ids.clone())
        .read(&mut environment, &["state", "res_name", "res_model_id"])
        .await
        .unwrap()
        .iter()
        .map(|row| row.get("state").cloned().unwrap())
        .collect();
    let read_on = Utc::now().date_naive();
    let expected: Vec<Value> = [-2, 0, 3]
        .map(|offset| {
            let deadline = today + Duration::days(offset);
            Value::from(match deadline.cmp(&read_on) {
                std::cmp::Ordering::Less => "overdue",
                std::cmp::Ordering::Equal => "today",
                std::cmp::Ordering::Greater => "planned",
            })
        })
        .into();
    assert_eq!(
        states, expected,
        "states follow the day they are read on, even past midnight"
    );
    let partner_row = &environment
        .browse("res.partner", vec![partner])
        .read(
            &mut environment,
            &["activity_state", "activity_summary", "activity_user_id"],
        )
        .await
        .unwrap()[0];
    assert_eq!(
        partner_row.get("activity_state"),
        Some(&Value::from("overdue"))
    );
    assert_eq!(
        partner_row.get("activity_summary"),
        Some(&Value::from("Late"))
    );
    assert_eq!(
        partner_row.get("activity_user_id"),
        Some(&Value::Integer(bob))
    );

    assert!(
        fixture
            .followers(&mut environment, "res.partner", partner)
            .await
            .contains(&bob_partner)
    );
    let assignments = fixture
        .search(
            &mut environment,
            "mail.message",
            json!([
                ["model", "=", "res.partner"],
                ["res_id", "=", partner],
                ["message_type", "=", "user_notification"]
            ]),
            &["id", "body"],
        )
        .await;
    assert_eq!(
        assignments.len(),
        3,
        "Bob is told of each activity Ana gave him"
    );
    let assignment = assignments[0]
        .get("id")
        .and_then(Value::as_integer)
        .unwrap();
    assert_eq!(
        fixture.notifications(&mut environment, assignment).await,
        vec![(bob_partner, "inbox".to_owned(), "ready".to_owned(), false)]
    );

    environment.commit().await.unwrap();
    let mut as_bob = fixture.as_user(bob).await;
    let groups = as_bob
        .browse("mail.activity", Vec::new())
        .call(&mut as_bob, "systray_activity_groups", json!({}))
        .await
        .unwrap();
    assert_eq!(groups[0]["model"], "res.partner");
    assert_eq!(groups[0]["name"], "Contact");
    assert_eq!(
        (
            groups[0]["overdue"].as_i64(),
            groups[0]["today"].as_i64(),
            groups[0]["planned"].as_i64()
        ),
        (Some(1), Some(1), Some(1))
    );
    assert_eq!(groups[0]["activities"][0]["res_name"], "Azure");
    let inbox = as_bob
        .browse("mail.notification", Vec::new())
        .call(&mut as_bob, "inbox_data", json!({}))
        .await
        .unwrap();
    assert_eq!(inbox["unread"], 3);
    assert_eq!(inbox["notifications"][0]["record_name"], "Azure");
    assert_eq!(inbox["notifications"][0]["author"][1], "ana");
    as_bob
        .browse("mail.activity", vec![ids[0]])
        .call(
            &mut as_bob,
            "action_feedback",
            json!({"feedback": "Called, all good"}),
        )
        .await
        .unwrap();
    let done = &fixture
        .search(
            &mut as_bob,
            "mail.activity",
            json!([["id", "=", ids[0]], ["active", "=", false]]),
            &["active", "date_done", "feedback", "state"],
        )
        .await[0];
    assert_eq!(done.get("state"), Some(&Value::from("done")));
    assert_eq!(done.get("date_done"), Some(&Value::Date(today)));
    let logged = fixture
        .search(
            &mut as_bob,
            "mail.message",
            json!([
                ["model", "=", "res.partner"],
                ["res_id", "=", partner],
                ["mail_activity_type_id", "=", call]
            ]),
            &["body", "subtype_id"],
        )
        .await;
    assert_eq!(logged.len(), 1);
    let body = logged[0].get("body").and_then(Value::as_text).unwrap();
    assert!(body.contains("Call done: Late"), "{body}");
    assert!(body.contains("Called, all good"), "{body}");
    assert_eq!(
        logged[0].get("subtype_id"),
        Some(&Value::Integer(
            fixture.reference(&mut as_bob, "mail.mt_activities").await
        ))
    );

    as_bob
        .browse("mail.activity", vec![ids[1]])
        .unlink(&mut as_bob)
        .await
        .unwrap();
    let partner_row = &as_bob
        .browse("res.partner", vec![partner])
        .read(&mut as_bob, &["activity_state"])
        .await
        .unwrap()[0];
    assert_eq!(
        partner_row.get("activity_state"),
        Some(&Value::from("planned"))
    );
}
