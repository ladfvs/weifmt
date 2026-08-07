#[path = "../src/format.rs"]
mod format;

use format::{format_record, format_wei, parse_wei, ParseError};

#[test]
fn formats_whole_ether() {
    assert_eq!(format_wei(1_000_000_000_000_000_000), "1");
}

#[test]
fn formats_fractional_ether() {
    assert_eq!(format_wei(1_234_500_000_000_000_000), "1.2345");
}

#[test]
fn formats_single_wei() {
    assert_eq!(format_wei(1), "0.000000000000000001");
}

#[test]
fn trims_trailing_fraction_zeros() {
    assert_eq!(format_wei(1_230_000_000_000_000_000), "1.23");
}

#[test]
fn parses_decimal_wei() {
    assert_eq!(parse_wei("1234500000000000000"), Ok(1_234_500_000_000_000_000));
}

#[test]
fn rejects_non_digits() {
    assert_eq!(parse_wei("12.3"), Err(ParseError::InvalidDigit));
}

#[test]
fn rejects_overflow() {
    let too_big = "340282366920938463463374607431768211456";
    assert_eq!(parse_wei(too_big), Err(ParseError::Overflow));
}

#[test]
fn formats_labeled_record() {
    let line = "dns-a=1000000000000000000";
    assert_eq!(format_record(line), Ok("dns-a 1".to_string()));
}

#[test]
fn rejects_empty_label() {
    assert_eq!(format_record("=1"), Err(ParseError::MissingLabel));
}
