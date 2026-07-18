use std::error::Error;
use std::fmt;

pub const WEI_DECIMALS: u32 = 18;
const WEI_SCALE: u128 = 1_000_000_000_000_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    InvalidDigit,
    Overflow,
    MissingLabel,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty amount"),
            ParseError::InvalidDigit => write!(f, "amount must contain digits only"),
            ParseError::Overflow => write!(f, "amount exceeds u128"),
            ParseError::MissingLabel => write!(f, "label before '=' is empty"),
        }
    }
}

impl Error for ParseError {}

pub fn format_wei(value: u128) -> String {
    let whole = value / WEI_SCALE;
    let fraction = value % WEI_SCALE;
    if fraction == 0 {
        return whole.to_string();
    }
    let mut digits = format!("{:018}", fraction);
    while digits.ends_with('0') {
        digits.pop();
    }
    format!("{whole}.{digits}")
}

pub fn parse_wei(input: &str) -> Result<u128, ParseError> {
    let text = input.trim();
    if text.is_empty() {
        return Err(ParseError::Empty);
    }
    let mut value: u128 = 0;
    for byte in text.bytes() {
        if !byte.is_ascii_digit() {
            return Err(ParseError::InvalidDigit);
        }
        let digit = u128::from(byte - b'0');
        value = value.checked_mul(10).ok_or(ParseError::Overflow)?;
        value = value.checked_add(digit).ok_or(ParseError::Overflow)?;
    }
    Ok(value)
}

pub fn format_record(line: &str) -> Result<String, ParseError> {
    let text = line.trim();
    if text.is_empty() {
        return Err(ParseError::Empty);
    }
    match text.split_once('=') {
        Some((label, amount)) => {
            let label = label.trim();
            if label.is_empty() {
                return Err(ParseError::MissingLabel);
            }
            let value = parse_wei(amount)?;
            Ok(format!("{label} {}", format_wei(value)))
        }
        None => {
            let value = parse_wei(text)?;
            Ok(format_wei(value))
        }
    }
}
