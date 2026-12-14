use chrono::NaiveDate;
use crisol_core::{FieldValues, Value};
use serde_json::json;

use crate::support::MailFixture;

#[tokio::test]
async fn plans_schedule_their_activities_around_the_plan_date() {
    let fixture = MailFixture::create("mail_activity_plan").await;
    let mut environment = fixture.superuser().await;
    let customer = fixture.partner(&mut environment, "Andina Textiles").await;
    let (ana, _) = fixture.user(&mut environment, "ana", "email").await;
    let (luis, _) = fixture.user(&mut environment, "luis", "email").await;
    let types = fixture
        .search(&mut environment, "mail.activity.type", json!([]), &["id"])
        .await;
    let call_type = types[0].get("id").and_then(Value::as_integer).unwrap();
    let plan = environment
        .create(
            "mail.activity.plan",
            vec![
                FieldValues::new()
                    .with("name", "Alta de cliente")
                    .with("res_model", "res.partner"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    environment
        .create(
            "mail.activity.plan.template",
            vec![
                FieldValues::new()
                    .with("plan_id", plan)
                    .with("sequence", 1)
                    .with("activity_type_id", call_type)
                    .with("summary", "Llamar de bienvenida")
                    .with("delay_count", 2)
                    .with("delay_unit", "days")
                    .with("delay_from", "before_plan_date"),
                FieldValues::new()
                    .with("plan_id", plan)
                    .with("sequence", 2)
                    .with("activity_type_id", call_type)
                    .with("summary", "Revisar el primer pedido")
                    .with("responsible_type", "other")
                    .with("responsible_id", luis)
                    .with("delay_count", 1)
                    .with("delay_unit", "weeks")
                    .with("delay_from", "after_plan_date"),
            ],
        )
        .await
        .unwrap();
    let wizard = |values: FieldValues| {
        values
            .with("res_model", "res.partner")
            .with("res_ids", format!("[{customer}]"))
    };
    let missing = environment
        .create(
            "mail.activity.schedule",
            vec![
                wizard(FieldValues::new())
                    .with("plan_id", plan)
                    .with("plan_on_demand_user_id", Value::Null),
            ],
        )
        .await
        .unwrap();
    assert!(
        missing
            .call(&mut environment, "action_schedule_plan", json!({}))
            .await
            .is_err()
    );

    let launch = environment
        .create(
            "mail.activity.schedule",
            vec![
                wizard(FieldValues::new())
                    .with("plan_id", plan)
                    .with(
                        "plan_date",
                        Value::Date(NaiveDate::from_ymd_opt(2027, 3, 10).unwrap()),
                    )
                    .with("plan_on_demand_user_id", ana),
            ],
        )
        .await
        .unwrap();
    let summary = launch
        .read(
            &mut environment,
            &["plan_summary", "has_on_demand_responsible"],
        )
        .await
        .unwrap();
    assert_eq!(
        summary[0].get("has_on_demand_responsible"),
        Some(&Value::Boolean(true))
    );
    let text = summary[0]
        .get("plan_summary")
        .and_then(Value::as_text)
        .unwrap_or_default()
        .to_owned();
    assert!(
        text.contains("2027-03-08") && text.contains("2027-03-17"),
        "{text}"
    );
    launch
        .call(&mut environment, "action_schedule_plan", json!({}))
        .await
        .unwrap();
    let activities = fixture
        .search(
            &mut environment,
            "mail.activity",
            json!([["res_model", "=", "res.partner"], ["res_id", "=", customer]]),
            &["summary", "date_deadline", "user_id"],
        )
        .await;
    let find = |summary: &str| {
        activities
            .iter()
            .find(|activity| activity.get("summary") == Some(&Value::from(summary)))
            .unwrap()
            .clone()
    };
    let welcome = find("Llamar de bienvenida");
    assert_eq!(
        welcome.get("date_deadline"),
        Some(&Value::Date(NaiveDate::from_ymd_opt(2027, 3, 8).unwrap()))
    );
    assert_eq!(
        welcome.get("user_id").and_then(Value::as_integer),
        Some(ana)
    );
    let review = find("Revisar el primer pedido");
    assert_eq!(
        review.get("date_deadline"),
        Some(&Value::Date(NaiveDate::from_ymd_opt(2027, 3, 17).unwrap()))
    );
    assert_eq!(
        review.get("user_id").and_then(Value::as_integer),
        Some(luis)
    );
    let messages = fixture
        .messages(&mut environment, "res.partner", customer)
        .await;
    assert!(messages.iter().any(|message| {
        message
            .get("body")
            .and_then(Value::as_text)
            .is_some_and(|body| body.contains("Alta de cliente"))
    }));

    let single = environment
        .create(
            "mail.activity.schedule",
            vec![
                wizard(FieldValues::new())
                    .with("activity_type_id", call_type)
                    .with("summary", "Enviar la cotización")
                    .with("activity_user_id", luis),
            ],
        )
        .await
        .unwrap();
    single
        .call(&mut environment, "action_schedule_activities", json!({}))
        .await
        .unwrap();
    let sent = fixture
        .search(
            &mut environment,
            "mail.activity",
            json!([["summary", "=", "Enviar la cotización"]]),
            &["user_id"],
        )
        .await;
    assert_eq!(
        sent[0].get("user_id").and_then(Value::as_integer),
        Some(luis)
    );
}
