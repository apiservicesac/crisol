use crisol_core::{ExternalIdentifier, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_resource::ResourceModule;
use crisol_testkit::TestDatabase;
use serde_json::json;

#[tokio::test]
async fn schedules_count_working_hours_and_plan_working_days() {
    let database =
        TestDatabase::with_modules("resource_work_hours", &[&BaseModule, &ResourceModule]).await;
    let mut environment = database.company_environment().await;
    let standard = environment
        .reference(&ExternalIdentifier::parse("resource.resource_calendar_std").unwrap())
        .await
        .unwrap();
    let calendar = environment
        .browse("resource.calendar", vec![standard])
        .read(&mut environment, &["tz"])
        .await
        .unwrap();
    assert!(
        calendar[0]
            .get("tz")
            .and_then(Value::as_text)
            .is_some_and(|tz| !tz.is_empty()),
        "{calendar:?}"
    );
    environment
        .browse("resource.calendar", vec![standard])
        .write(&mut environment, FieldValues::new().with("tz", "UTC"))
        .await
        .unwrap();
    let call = async |environment: &mut crisol_orm::Environment,
                      method: &str,
                      arguments: serde_json::Value| {
        environment
            .browse("resource.calendar", vec![standard])
            .call(environment, method, arguments)
            .await
            .unwrap()
    };
    let week = call(
        &mut environment,
        "get_work_hours_count",
        json!({ "start": "2027-03-01T00:00:00Z", "end": "2027-03-08T00:00:00Z" }),
    )
    .await;
    assert_eq!(
        week,
        json!(40.0),
        "Monday to Friday, eight hours a day, lunch excluded"
    );
    let morning = call(
        &mut environment,
        "get_work_hours_count",
        json!({ "start": "2027-03-01T10:00:00Z", "end": "2027-03-01T14:30:00Z" }),
    )
    .await;
    assert_eq!(morning, json!(3.5));

    environment
        .create(
            "resource.calendar.leaves",
            vec![
                FieldValues::new()
                    .with("name", "Holiday")
                    .with("calendar_id", standard)
                    .with("date_from", Value::from("2027-03-03 00:00:00"))
                    .with("date_to", Value::from("2027-03-04 00:00:00")),
            ],
        )
        .await
        .unwrap();
    let with_holiday = call(
        &mut environment,
        "get_work_hours_count",
        json!({ "start": "2027-03-01T00:00:00Z", "end": "2027-03-08T00:00:00Z" }),
    )
    .await;
    assert_eq!(with_holiday, json!(32.0));

    let three_days = call(
        &mut environment,
        "plan_days",
        json!({ "start": "2027-03-01T08:00:00Z", "days": 3 }),
    )
    .await;
    assert_eq!(
        three_days,
        json!("2027-03-04T17:00:00+00:00"),
        "the holiday on Wednesday is skipped"
    );
    let twelve_hours = call(
        &mut environment,
        "plan_days",
        json!({ "start": "2027-03-01T08:00:00Z", "hours": 12.0 }),
    )
    .await;
    assert_eq!(twelve_hours, json!("2027-03-02T12:00:00+00:00"));
    let weekend = call(
        &mut environment,
        "get_work_hours_count",
        json!({ "start": "2027-03-06T00:00:00Z", "end": "2027-03-08T00:00:00Z" }),
    )
    .await;
    assert_eq!(weekend, json!(0.0));
}
