//! Strict Roman numeral conversion with canonical round-trip validation.
//!
//! The parser accepts the classical range 1..=3999. A numeral is considered
//! valid only when its parsed value can be written back as the same canonical
//! numeral. This makes subtractive notation strict without a separate grammar
//! table for every malformed combination.

use std::fmt;

/// Supported minimum value.
pub const MIN_VALUE: u32 = 1;
/// Supported maximum value.
pub const MAX_VALUE: u32 = 3999;

/// Errors returned by Roman numeral parsing and formatting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RomanError {
    /// The input was empty after trimming whitespace.
    Empty,
    /// The input contained a character outside I, V, X, L, C, D, M.
    InvalidSymbol(char),
    /// A value fell outside the supported 1..=3999 range.
    OutOfRange(u32),
    /// The numeral parsed but is not the canonical spelling of its value.
    NonCanonical(String),
}

impl fmt::Display for RomanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RomanError::Empty => write!(f, "numeral is empty"),
            RomanError::InvalidSymbol(c) => write!(f, "invalid Roman symbol: {c}"),
            RomanError::OutOfRange(v) => write!(f, "value outside 1..=3999: {v}"),
            RomanError::NonCanonical(s) => write!(f, "non-canonical Roman numeral: {s}"),
        }
    }
}

impl std::error::Error for RomanError {}

fn symbol_value(c: char) -> Option<u32> {
    match c {
        'I' => Some(1),
        'V' => Some(5),
        'X' => Some(10),
        'L' => Some(50),
        'C' => Some(100),
        'D' => Some(500),
        'M' => Some(1000),
        _ => None,
    }
}

/// Parse a Roman numeral and enforce canonical subtractive notation.
///
/// Lowercase input and surrounding whitespace are accepted. The returned value
/// is guaranteed to round-trip through [`int_to_roman`].
pub fn roman_to_int(input: &str) -> Result<u32, RomanError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(RomanError::Empty);
    }

    let upper = trimmed.to_ascii_uppercase();
    let chars: Vec<char> = upper.chars().collect();

    for &c in &chars {
        if symbol_value(c).is_none() {
            return Err(RomanError::InvalidSymbol(c));
        }
    }

    let mut total = 0u32;
    let mut index = 0usize;
    while index < chars.len() {
        let current = symbol_value(chars[index]).expect("validated symbol");
        if index + 1 < chars.len() {
            let next = symbol_value(chars[index + 1]).expect("validated symbol");
            if current < next {
                total += next - current;
                index += 2;
                continue;
            }
        }
        total += current;
        index += 1;
    }

    if !(MIN_VALUE..=MAX_VALUE).contains(&total) {
        return Err(RomanError::OutOfRange(total));
    }

    let canonical = int_to_roman(total)?;
    if canonical != upper {
        return Err(RomanError::NonCanonical(upper));
    }

    Ok(total)
}

/// Format an integer as a canonical Roman numeral.
pub fn int_to_roman(mut value: u32) -> Result<String, RomanError> {
    if !(MIN_VALUE..=MAX_VALUE).contains(&value) {
        return Err(RomanError::OutOfRange(value));
    }

    const TABLE: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];

    let mut out = String::new();
    for &(amount, symbol) in TABLE.iter() {
        while value >= amount {
            out.push_str(symbol);
            value -= amount;
        }
    }

    Ok(out)
}
