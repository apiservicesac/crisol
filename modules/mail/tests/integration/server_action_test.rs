use crisol_core::{FieldValues, Value};
use crisol_orm::Environment;
use serde_json::json;

use crate::support::MailFixture;

async fn partner_model(fixture: &MailFixture, environment: &mut Environment) -> i64 {
    fixture
        .search(
            environment,
            "ir.model",
            json!([["model", "=", "res.partner"]]),
            &["id"],
        )
        .await[0]
        .get("id")
        .and_then(Value::as_integer)
        .unwrap()
}

async fn run_action(environment: &mut Environment, values: FieldValues, ids: &[i64]) {
    let action = environment
        .create("ir.actions.server", vec![values.with("name", "Action")])
        .await
        .unwrap()
        .ids()[0];
    environment
        .browse("ir.actions.server", vec![action])
        .call(
            environment,
            "run",
            json!({ "active_model": "res.partner", "active_ids": ids }),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn send_email_actions_queue_mails_or_post_on_the_record() {
    let fixture = MailFixture::create("mail_server_action_post").await;
    let mut environment = fixture.superuser().await;
    let model = partner_model(&fixture, &mut environment).await;
    let partner = fixture.partner(&mut environment, "Andina Textiles").await;
    let template = environment
        .create(
            "mail.template",
            vec![
                FieldValues::new()
                    .with("name", "Follow-up")
                    .with("model_id", model)
                    .with("subject", "Follow-up for {{ object.name }}")
                    .with("body_html", "<p>Hello <t t-out=\"object.name\"/></p>")
                    .with("email_to", "andina@example.com"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let action = FieldValues::new()
        .with("model_id", model)
        .with("state", "mail_post")
        .with("template_id", template);

    run_action(&mut environment, action.clone(), &[partner]).await;
    let mails = fixture
        .search(
            &mut environment,
            "mail.mail",
            json!([["res_id", "=", partner], ["model", "=", "res.partner"]]),
            &["subject"],
        )
        .await;
    assert_eq!(mails.len(), 1);
    assert_eq!(
        mails[0].get("subject"),
        Some(&Value::from("Follow-up for Andina Textiles"))
    );

    run_action(
        &mut environment,
        action.with("mail_post_method", "note"),
        &[partner],
    )
    .await;
    let note = environment
        .reference(&crisol_core::ExternalIdentifier::parse("mail.mt_note").unwrap())
        .await
        .unwrap();
    let messages = fixture
        .messages(&mut environment, "res.partner", partner)
        .await;
    let note_body = messages.iter().find_map(|message| {
        (message.get("subtype_id") == Some(&Value::Integer(note)))
            .then(|| message.get("body").cloned())
            .flatten()
            .filter(|body| body != &Value::from("<p>Contact created</p>"))
    });
    assert_eq!(note_body, Some(Value::from("<p>Hello Andina Textiles</p>")));
}

#[tokio::test]
async fn follower_actions_add_and_remove_contacts() {
    let fixture = MailFixture::create("mail_server_action_followers").await;
    let mut environment = fixture.superuser().await;
    let model = partner_model(&fixture, &mut environment).await;
    let customer = fixture.partner(&mut environment, "Andina Textiles").await;
    let seller = fixture.partner(&mut environment, "Lucía Paredes").await;
    let followers = FieldValues::new()
        .with("model_id", model)
        .with("partner_ids", Value::Ids(vec![seller]));

    run_action(
        &mut environment,
        followers.clone().with("state", "followers"),
        &[customer],
    )
    .await;
    assert!(
        fixture
            .followers(&mut environment, "res.partner", customer)
            .await
            .contains(&seller)
    );

    run_action(
        &mut environment,
        followers.with("state", "remove_followers"),
        &[customer],
    )
    .await;
    assert!(
        !fixture
            .followers(&mut environment, "res.partner", customer)
            .await
            .contains(&seller)
    );
}

#[tokio::test]
async fn activity_actions_schedule_one_activity_per_record() {
    let fixture = MailFixture::create("mail_server_action_activity").await;
    let mut environment = fixture.superuser().await;
    let model = partner_model(&fixture, &mut environment).await;
    let administrator = fixture.reference(&mut environment, "base.user_admin").await;
    let call = fixture
        .reference(&mut environment, "mail.mail_activity_data_call")
        .await;
    let customers = vec![
        fixture.partner(&mut environment, "Andina Textiles").await,
        fixture.partner(&mut environment, "Café Altura").await,
    ];
    run_action(
        &mut environment,
        FieldValues::new()
            .with("model_id", model)
            .with("state", "next_activity")
            .with("activity_type_id", call)
            .with("activity_summary", "Call about the renewal")
            .with("activity_date_deadline_range", 2)
            .with("activity_date_deadline_range_type", "weeks")
            .with("activity_user_id", administrator),
        &customers,
    )
    .await;
    let activities = fixture
        .search(
            &mut environment,
            "mail.activity",
            json!([
                ["res_model", "=", "res.partner"],
                ["res_id", "in", customers]
            ]),
            &["summary", "user_id", "date_deadline", "automated"],
        )
        .await;
    assert_eq!(activities.len(), 2);
    let Some(Value::Date(deadline)) = activities[0].get("date_deadline") else {
        panic!("no deadline");
    };
    let today = chrono::Utc::now().date_naive();
    assert!((*deadline - today).num_days().abs_diff(14) <= 1);
    assert_eq!(
        activities[0].get("user_id").and_then(Value::as_integer),
        Some(administrator)
    );
    assert_eq!(
        activities[0].get("summary"),
        Some(&Value::from("Call about the renewal"))
    );
}
