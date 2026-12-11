#[path = "../src/format.rs"]
mod format;

use format::{format_wei, parse_wei, WeiError};

#[test]
fn parses_value_with_surrounding_space() {
    assert_eq!(parse_wei(" 42 "), Ok(42));
}

#[test]
fn rejects_sign() {
    assert_eq!(parse_wei("-1"), Err(WeiError::InvalidDigit('-')));
}

#[test]
fn formats_ten_ether() {
    assert_eq!(format_wei(10_000_000_000_000_000_000), "10");
}

#[test]
fn formats_trailing_zeroes() {
    assert_eq!(format_wei(2_500_000_000_000_000_000), "2.5");
}
