mod common;

use common::fixture;
use csgt_utils::{HUMAN_TO_MYSQL_FAILURE, MYSQL_TO_HUMAN_FAILURE, human_to_mysql_date, mysql_to_human_date};
use serde_json::Value;

type Convert = fn(&str, &str) -> Option<String>;

/// Dates and times that do not exist. Carbon rolls them over (the fixtures record that); this port rejects them.
const IMPOSSIBLE: [&str; 13] = [
    "29/02/2023",
    "2023-02-31",
    "2023-02-30 10:00",
    "2023-04-31",
    "2023-13-01",
    "2023-12-32",
    "2023-00-10",
    "2023-12-00",
    "0000-00-00",
    "0000-00-00 00:00",
    "2023-12-25 24:00",
    "2023-12-25 08:60",
    "2023-12-25 99:99",
];

/// Replays every recorded call `[date, separator?]`. PHP's failure sentinel and its rollovers become `None`.
fn assert_parity(case: &str, convert: Convert, sentinel: &str) {
    for row in fixture(case).as_array().expect("rows") {
        let date = row["input"][0].as_str().expect("date");
        let separator = row["input"].get(1).and_then(Value::as_str).unwrap_or("/");
        let expected = row["output"].as_str().expect("PHP output");

        let impossible = IMPOSSIBLE.contains(&date);
        let want = (expected != sentinel && !impossible).then(|| expected.to_string());
        assert_eq!(convert(date, separator), want, "case {case}, input {}", row["input"]);
    }
}

#[test]
fn human_dates_become_mysql_dates() {
    assert_parity("dates-human-to-mysql", human_to_mysql_date, HUMAN_TO_MYSQL_FAILURE);
}

#[test]
fn human_dates_that_do_not_exist_are_none_where_carbon_rolls_over() {
    for row in fixture("dates-human-to-mysql-overflow").as_array().expect("rows") {
        let date = row["input"][0].as_str().expect("date");

        assert_ne!(row["output"], HUMAN_TO_MYSQL_FAILURE, "PHP rolled {date} over");
        assert_eq!(human_to_mysql_date(date, "/"), None, "input {date}");
    }
}

#[test]
fn leap_days_exist_only_in_leap_years() {
    assert_eq!(human_to_mysql_date("29/02/2024", "/").as_deref(), Some("2024-02-29"));
    assert_eq!(human_to_mysql_date("29/02/1900", "/"), None);
    assert_eq!(human_to_mysql_date("29/02/2000", "/").as_deref(), Some("2000-02-29"));
    assert_eq!(
        mysql_to_human_date("2023-04-30 23:59", "/").as_deref(),
        Some("30/04/2023 23:59")
    );
}

#[test]
fn unparseable_human_dates_are_none() {
    assert_parity(
        "dates-human-to-mysql-invalid",
        human_to_mysql_date,
        HUMAN_TO_MYSQL_FAILURE,
    );
}

#[test]
fn field_widths_and_stray_characters() {
    assert_parity(
        "dates-human-to-mysql-digits",
        human_to_mysql_date,
        HUMAN_TO_MYSQL_FAILURE,
    );
}

#[test]
fn mysql_dates_become_human_dates() {
    assert_parity("dates-mysql-to-human", mysql_to_human_date, MYSQL_TO_HUMAN_FAILURE);
}

#[test]
fn failure_sentinels_are_the_strings_php_returns() {
    assert_eq!(HUMAN_TO_MYSQL_FAILURE, "0000-00-00 00:00");
    assert_eq!(MYSQL_TO_HUMAN_FAILURE, "00-00-0000 00:00");
}
