mod common;

use common::fixture;
use csgt_utils::{Currency, SpellOutError, SpellOutOptions, UnknownCurrency, spell_out};
use serde_json::Value;

/// Runs one recorded call: a bare amount, or `[amount, currency, decimals, separator, word]`.
fn call(input: &Value) -> Result<String, SpellOutError> {
    let args = match input {
        Value::String(amount) => vec![Value::String(amount.clone())],
        Value::Array(args) => args.clone(),
        other => panic!("unexpected input {other}"),
    };
    let mut options = SpellOutOptions::default();

    // PHP treats an empty currency like null.
    if let Some(code) = args.get(1).and_then(Value::as_str).filter(|code| !code.is_empty()) {
        options.currency = Some(code.parse().expect("known currency"));
    }
    if let Some(decimals) = args.get(2).and_then(Value::as_u64) {
        options.decimals = decimals as usize;
    }
    if let Some(separator) = args.get(3).and_then(Value::as_str) {
        options.separator = separator;
    }
    if let Some(word) = args.get(4).and_then(Value::as_str) {
        options.separator_word = word;
    }

    spell_out(args[0].as_str().expect("amount"), &options)
}

/// What PHP printed, minus the invisible soft hyphens ICU adds (ADR 0006).
fn php_text(row: &Value) -> String {
    row["output"].as_str().expect("PHP output").replace('\u{ad}', "")
}

fn assert_parity(case: &str) {
    for row in fixture(case).as_array().expect("rows") {
        let expected = php_text(row);

        assert_eq!(
            call(&row["input"]).as_deref(),
            Ok(expected.as_str()),
            "case {case}, input {}",
            row["input"]
        );
    }
}

#[test]
fn integers_across_every_irregular_range() {
    assert_parity("spellout-integers");
}

#[test]
fn uno_loses_its_o_only_when_it_is_the_whole_integer_part() {
    assert_parity("spellout-uno");
}

#[test]
fn currencies_are_singular_only_for_one() {
    assert_parity("spellout-currency");
}

#[test]
fn decimals_keep_leading_zeros_and_are_right_padded() {
    assert_parity("spellout-decimals");
}

#[test]
fn counts_before_a_scale_word_take_un_and_unhyphenated_hundreds() {
    // PHP's ICU hides a soft hyphen (U+00AD) in seis-, sete-, ocho- and nove-cientos before a scale word.
    for row in fixture("spellout-scales").as_array().expect("rows") {
        let input = row["input"].as_str().expect("amount");

        match row["output"].as_str().expect("PHP output") {
            _ if input.len() <= 18 => {
                let expected = php_text(row);
                assert_eq!(call(&row["input"]).as_deref(), Ok(expected.as_str()), "input {input}")
            }
            _ => assert_eq!(call(&row["input"]), Err(SpellOutError::TooLarge), "input {input}"),
        }
    }
}

/// Inputs PHP accepts by coercing them through `float`, which this port rejects (ADR 0002).
const STRICTER_THAN_PHP: [&str; 6] = ["1e3", " 5", "5 ", "1.5e2", "1000000000000000000000", "150.75"];

#[test]
fn what_php_cannot_format_is_an_error() {
    for row in fixture("spellout-edge").as_array().expect("rows") {
        let input = &row["input"];
        let result = call_lenient(input);

        match (row.get("error"), row["output"].as_str()) {
            (Some(_), _) => assert!(result.is_err(), "input {input}: PHP raised {}", row["error"]),
            (None, Some(_)) if is_stricter(input) => {
                assert!(
                    result.is_err(),
                    "input {input} is stricter than PHP (PHP gave {})",
                    row["output"]
                )
            }
            (None, Some(_)) => assert_eq!(result.as_deref(), Ok(php_text(row).as_str()), "input {input}"),
            _ => unreachable!(),
        }
    }
}

/// `call`, but an unknown currency code becomes an error instead of a panic.
fn call_lenient(input: &Value) -> Result<String, SpellOutError> {
    match input
        .get(1)
        .and_then(Value::as_str)
        .filter(|code| !code.is_empty())
        .map(str::parse::<Currency>)
    {
        Some(Err(_)) => Err(SpellOutError::InvalidAmount),
        _ => call(input),
    }
}

fn is_stricter(input: &Value) -> bool {
    let amount = input.as_str().or_else(|| input[0].as_str()).expect("amount");
    let wrong_separator = input.get(3).and_then(Value::as_str) == Some(",") && amount.contains('.');

    STRICTER_THAN_PHP.contains(&amount) && !amount.is_empty() || wrong_separator
}

#[test]
fn unknown_currency_code_is_rejected() {
    assert_eq!("EUR".parse::<Currency>(), Err(UnknownCurrency("EUR".into())));
    assert_eq!("Q".parse(), Ok(Currency::Q));
    assert_eq!("GTQ".parse(), Ok(Currency::Gtq));
    assert_eq!("US$".parse(), Ok(Currency::UsDollar));
}

#[test]
fn amounts_that_are_not_digits_are_invalid() {
    let options = SpellOutOptions::default();

    for amount in ["", "abc", "-", "5a", ".5", "1.x", "--5", "+5"] {
        assert_eq!(
            spell_out(amount, &options),
            Err(SpellOutError::InvalidAmount),
            "amount {amount:?}"
        );
    }
}

#[test]
fn an_empty_separator_is_invalid() {
    let options = SpellOutOptions {
        separator: "",
        ..Default::default()
    };

    assert_eq!(spell_out("5", &options), Err(SpellOutError::InvalidAmount));
}

#[test]
fn eighteen_digit_parts_are_too_large() {
    let options = SpellOutOptions::default();

    assert_eq!(spell_out("1000000000000000000", &options), Err(SpellOutError::TooLarge));
    assert_eq!(
        spell_out("1.1000000000000000000", &options),
        Err(SpellOutError::TooLarge)
    );
    assert!(spell_out("999999999999999999", &options).is_ok());
}

#[test]
fn errors_explain_themselves() {
    assert_eq!(
        UnknownCurrency("EUR".into()).to_string(),
        "unknown currency \"EUR\"; expected Q, GTQ or US$"
    );
    assert_eq!(
        SpellOutError::InvalidAmount.to_string(),
        "the amount is not a decimal number"
    );
    assert_eq!(
        SpellOutError::TooLarge.to_string(),
        "a part of the amount has more than 18 digits"
    );
}

#[test]
fn output_never_contains_a_soft_hyphen() {
    let options = SpellOutOptions::default();

    for amount in ["600000", "700000", "800000", "900000", "901000000", "999999999999"] {
        assert!(
            !spell_out(amount, &options).expect("spells").contains('\u{ad}'),
            "amount {amount}"
        );
    }
}
