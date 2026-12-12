use chrono::NaiveDate;
use crisol_core::{CrisolError, DateGranularity, FieldKind, GroupBy};

#[test]
fn a_grouping_is_a_field_and_a_period() {
    assert_eq!(GroupBy::parse("city").unwrap(), GroupBy::field("city"));
    assert_eq!(
        GroupBy::parse("date_order:year").unwrap(),
        GroupBy::period("date_order", DateGranularity::Year)
    );
    assert!(matches!(
        GroupBy::parse("date_order:fortnight"),
        Err(CrisolError::InvalidGroupBy(_))
    ));
}

#[test]
fn only_dates_have_periods_and_months_are_the_default() {
    assert_eq!(
        GroupBy::field("date_order").granularity_for(&FieldKind::DateTime),
        Ok(Some(DateGranularity::Month))
    );
    assert_eq!(
        GroupBy::field("city").granularity_for(&FieldKind::Char),
        Ok(None)
    );
    assert!(
        GroupBy::period("city", DateGranularity::Day)
            .granularity_for(&FieldKind::Char)
            .is_err()
    );
}

#[test]
fn a_period_knows_its_first_day_and_the_next_one() {
    let day = |text: &str| text.parse::<NaiveDate>().unwrap();
    for (granularity, bucket, start, end) in [
        (
            DateGranularity::Day,
            "2026-12-31",
            "2026-12-31",
            "2027-01-01",
        ),
        (
            DateGranularity::Month,
            "2026-12",
            "2026-12-01",
            "2027-01-01",
        ),
        (DateGranularity::Year, "2026", "2026-01-01", "2027-01-01"),
    ] {
        assert_eq!(granularity.range(bucket), Some((day(start), day(end))));
    }
    assert_eq!(DateGranularity::Month.range("soon"), None);
}
