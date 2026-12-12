use chrono::{Datelike, NaiveDate, Utc};
use crisol_core::{Domain, FieldValues, Order, Value};
use crisol_module_base::BaseModule;
use crisol_module_base::services::{SequenceAffix, SequenceNumber};
use crisol_orm::SearchOptions;
use crisol_testkit::TestDatabase;
use serde_json::json;

#[test]
fn placeholders_take_the_document_range_and_current_dates() {
    let now = Utc::now();
    let document = NaiveDate::from_ymd_opt(2026, 3, 9).unwrap();
    let range_start = NaiveDate::from_ymd_opt(2025, 7, 1).unwrap();
    let affix = SequenceAffix::new(now, Some(document), Some(range_start));
    assert_eq!(
        affix
            .fill("INV/%(year)s/%(month)s/%(range_y)s/%(doy)s/%(isoweek)s/")
            .as_deref(),
        Some("INV/2026/03/25/068/11/")
    );
    assert_eq!(
        affix.fill("%(current_year)s 100%%").unwrap(),
        format!("{} 100%", now.year())
    );
    assert_eq!(affix.fill("%(unknown)s"), None);
    assert_eq!(affix.fill("%(year"), None);
}

#[tokio::test]
async fn numbers_follow_the_step_padding_and_date_ranges() {
    let database = TestDatabase::with_modules("base_sequences", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let sequences = environment
        .create(
            "ir.sequence",
            vec![
                FieldValues::new()
                    .with("name", "Orders")
                    .with("code", "sale.order")
                    .with("prefix", "SO")
                    .with("padding", 3)
                    .with("number_increment", 5),
                FieldValues::new()
                    .with("name", "Invoices")
                    .with("code", "account.move")
                    .with("prefix", "INV/%(range_year)s/")
                    .with("padding", 4)
                    .with("use_date_range", true),
            ],
        )
        .await
        .unwrap();
    assert_eq!(
        SequenceNumber::next(&mut environment, "sale.order")
            .await
            .unwrap(),
        "SO001"
    );
    assert_eq!(
        SequenceNumber::next(&mut environment, "sale.order")
            .await
            .unwrap(),
        "SO006"
    );

    let day = |month, day| NaiveDate::from_ymd_opt(2026, month, day);
    let invoices = sequences.ids()[1];
    let mut numbers = Vec::new();
    for date in [day(2, 1), day(5, 1), day(1, 3)] {
        numbers.push(
            SequenceNumber::next_by_id(&mut environment, invoices, date)
                .await
                .unwrap(),
        );
    }
    numbers.push(
        SequenceNumber::next_by_id(
            &mut environment,
            invoices,
            NaiveDate::from_ymd_opt(2027, 1, 1),
        )
        .await
        .unwrap(),
    );
    assert_eq!(
        numbers,
        [
            "INV/2026/0001",
            "INV/2026/0002",
            "INV/2026/0003",
            "INV/2027/0001"
        ]
    );
    let ranges = environment
        .search_read(
            "ir.sequence.date_range",
            &Domain::equal("sequence_id", json!(invoices)),
            &["date_from", "date_to", "number_next"],
            &SearchOptions::new().order(Order::by("date_from")),
        )
        .await
        .unwrap();
    let summary: Vec<(Value, Value, Value)> = ranges
        .iter()
        .map(|range| {
            (
                range.get("date_from").cloned().unwrap(),
                range.get("date_to").cloned().unwrap(),
                range.get("number_next").cloned().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            (
                Value::Date(day(1, 1).unwrap()),
                Value::Date(day(12, 31).unwrap()),
                Value::Integer(4)
            ),
            (
                Value::Date(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()),
                Value::Date(NaiveDate::from_ymd_opt(2027, 12, 31).unwrap()),
                Value::Integer(2)
            ),
        ],
        "one range per year, created on first use"
    );

    environment
        .browse("ir.sequence", vec![sequences.ids()[0]])
        .write(
            &mut environment,
            FieldValues::new().with("prefix", "%(nope)s"),
        )
        .await
        .unwrap();
    assert!(
        SequenceNumber::next(&mut environment, "sale.order")
            .await
            .is_err(),
        "unknown placeholders are refused"
    );
}
