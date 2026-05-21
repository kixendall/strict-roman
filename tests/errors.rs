use roman_core::{int_to_roman, roman_to_int, RomanError};

#[test]
fn invalid_symbol_message_names_character() {
    let error = roman_to_int("MCMXCIVQ").unwrap_err();
    assert_eq!(error, RomanError::InvalidSymbol('Q'));
    assert_eq!(error.to_string(), "invalid Roman symbol: Q");
}

#[test]
fn out_of_range_message_names_value() {
    let error = int_to_roman(4000).unwrap_err();
    assert_eq!(error, RomanError::OutOfRange(4000));
    assert_eq!(error.to_string(), "value outside 1..=3999: 4000");
}

#[test]
fn non_canonical_message_keeps_input() {
    let error = roman_to_int("IC").unwrap_err();
    assert_eq!(error, RomanError::NonCanonical("IC".to_string()));
    assert_eq!(error.to_string(), "non-canonical Roman numeral: IC");
}

#[test]
fn empty_message_is_stable() {
    let error = roman_to_int("").unwrap_err();
    assert_eq!(error, RomanError::Empty);
    assert_eq!(error.to_string(), "numeral is empty");
}
