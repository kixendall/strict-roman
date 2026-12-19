use roman_core::{int_to_roman, roman_to_int, RomanError};

#[test]
fn parses_canonical_subtractive_pairs() {
    assert_eq!(roman_to_int("IV"), Ok(4));
    assert_eq!(roman_to_int("IX"), Ok(9));
    assert_eq!(roman_to_int("XL"), Ok(40));
    assert_eq!(roman_to_int("XC"), Ok(90));
    assert_eq!(roman_to_int("CD"), Ok(400));
    assert_eq!(roman_to_int("CM"), Ok(900));
    assert_eq!(roman_to_int("MCMXCIV"), Ok(1994));
}

#[test]
fn accepts_lowercase_and_whitespace() {
    assert_eq!(roman_to_int("  mcmxciv\n"), Ok(1994));
}

#[test]
fn rejects_empty_input() {
    assert_eq!(roman_to_int(""), Err(RomanError::Empty));
    assert_eq!(roman_to_int("   "), Err(RomanError::Empty));
}

#[test]
fn rejects_unknown_symbols() {
    assert_eq!(roman_to_int("MCMXCIVQ"), Err(RomanError::InvalidSymbol('Q')));
}

#[test]
fn rejects_non_canonical_repetition() {
    assert_eq!(roman_to_int("IIII"), Err(RomanError::NonCanonical("IIII".to_string())));
    assert_eq!(roman_to_int("XXXX"), Err(RomanError::NonCanonical("XXXX".to_string())));
    assert_eq!(roman_to_int("LL"), Err(RomanError::NonCanonical("LL".to_string())));
}

#[test]
fn rejects_misplaced_subtractive_pairs() {
    assert_eq!(roman_to_int("IC"), Err(RomanError::NonCanonical("IC".to_string())));
    assert_eq!(roman_to_int("IL"), Err(RomanError::NonCanonical("IL".to_string())));
    assert_eq!(roman_to_int("VX"), Err(RomanError::NonCanonical("VX".to_string())));
}

#[test]
fn enforces_supported_range() {
    assert_eq!(roman_to_int("MMMM"), Err(RomanError::OutOfRange(4000)));
    assert_eq!(int_to_roman(0), Err(RomanError::OutOfRange(0)));
    assert_eq!(int_to_roman(4000), Err(RomanError::OutOfRange(4000)));
}

#[test]
fn formats_canonical_values() {
    assert_eq!(int_to_roman(1), Ok("I".to_string()));
    assert_eq!(int_to_roman(4), Ok("IV".to_string()));
    assert_eq!(int_to_roman(1994), Ok("MCMXCIV".to_string()));
    assert_eq!(int_to_roman(3999), Ok("MMMCMXCIX".to_string()));
}

#[test]
fn round_trips_every_supported_value() {
    for value in 1..=3999 {
        let numeral = int_to_roman(value).expect("supported value");
        assert_eq!(roman_to_int(&numeral), Ok(value));
    }
}
