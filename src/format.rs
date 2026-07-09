//! Exact integer formatting for wei amounts.
//!
//! One ether is 10^18 wei. The formatter keeps all arithmetic in `u128`
//! and only removes zeroes from the fractional part at the end.

use std::fmt;

/// Number of wei in one ether.
pub const WEI_PER_ETHER: u128 = 1_000_000_000_000_000_000;

/// Errors produced while reading a wei amount from text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeiError {
    /// The input was empty after trimming whitespace.
    Empty,
    /// A character was not an ASCII digit.
    InvalidDigit(char),
    /// The decimal value does not fit in a `u128`.
    Overflow,
}

impl fmt::Display for WeiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WeiError::Empty => write!(f, "wei amount is empty"),
            WeiError::InvalidDigit(ch) => write!(f, "invalid digit in wei amount: {ch}"),
            WeiError::Overflow => write!(f, "wei amount is too large for u128"),
        }
    }
}

impl std::error::Error for WeiError {}

/// Parse a non-negative decimal wei amount.
///
/// Only ASCII digits are accepted after trimming surrounding whitespace.
/// Signs, decimal points, and separators are rejected on purpose.
pub fn parse_wei(input: &str) -> Result<u128, WeiError> {
    let text = input.trim();
    if text.is_empty() {
        return Err(WeiError::Empty);
    }

    let mut value = 0u128;
    for ch in text.chars() {
        let digit = ch.to_digit(10).ok_or(WeiError::InvalidDigit(ch))?;
        value = value.checked_mul(10).ok_or(WeiError::Overflow)?;
        value = value
            .checked_add(digit as u128)
            .ok_or(WeiError::Overflow)?;
    }
    Ok(value)
}

/// Format a wei value as an ether string without floating point.
///
/// The result has no trailing zeroes in the fractional part. A value that
/// is an exact number of ethers is printed without a decimal point.
pub fn format_wei(wei: u128) -> String {
    let whole = wei / WEI_PER_ETHER;
    let mut fraction = wei % WEI_PER_ETHER;
    if fraction == 0 {
        return whole.to_string();
    }

    let mut digits = [b'0'; 18];
    for slot in digits.iter_mut().rev() {
        *slot = b'0' + (fraction % 10) as u8;
        fraction /= 10;
    }

    let text = std::str::from_utf8(&digits).expect("fraction digits are ASCII");
    let trimmed = text.trim_end_matches('0');
    format!("{whole}.{trimmed}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_zero() {
        assert_eq!(parse_wei("0"), Ok(0));
    }

    #[test]
    fn parses_large_value() {
        assert_eq!(parse_wei("1234500000000000000"), Ok(1_234_500_000_000_000_000));
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(parse_wei("   "), Err(WeiError::Empty));
    }

    #[test]
    fn rejects_non_digits() {
        assert_eq!(parse_wei("12x"), Err(WeiError::InvalidDigit('x')));
    }

    #[test]
    fn rejects_overflow() {
        let too_large = "340282366920938463463374607431768211456";
        assert_eq!(parse_wei(too_large), Err(WeiError::Overflow));
    }

    #[test]
    fn formats_zero() {
        assert_eq!(format_wei(0), "0");
    }

    #[test]
    fn formats_whole_ether() {
        assert_eq!(format_wei(WEI_PER_ETHER), "1");
    }

    #[test]
    fn formats_fractional_ether() {
        assert_eq!(format_wei(1_234_500_000_000_000_000), "1.2345");
    }

    #[test]
    fn formats_one_wei() {
        assert_eq!(format_wei(1), "0.000000000000000001");
    }

    #[test]
    fn trims_fractional_zeroes() {
        assert_eq!(format_wei(1_200_000_000_000_000_000), "1.2");
    }
}
