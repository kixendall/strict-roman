# strict-roman

Strict Roman numeral conversion for scripts that need canonical values rather than permissive parsing.

## Motivation

Roman numerals are compact but easy to malform. This crate treats canonical form as part of validity: a numeral must parse and also round-trip through the canonical writer.

## Behavior

- Accepts uppercase or lowercase input and trims surrounding whitespace.
- Supports values from 1 to 3999 inclusive.
- Rejects unknown symbols, empty input, and out-of-range values.
- Applies subtractive pairs only through the canonical round-trip check.
- Returns a custom `RomanError` enum for callers that need to branch on failure.
- Converts integers back to canonical Roman numerals.

Edge cases:
- `IIII` is rejected even though a permissive parser could read it as 4.
- `IC` is rejected because 99 must be written `XCIX`.
- `MMMM` is rejected because 4000 exceeds the supported range.

## Usage

```sh
cargo run -- MCMXCIV --to int
cargo run -- 1994 --to roman
```

Sample output:

```text
1994
MCMXCIV
```

## Validation notes

The parser first sums symbol values with subtractive handling, then writes the result back to a canonical numeral and compares. This catches repeated subtractive symbols, misplaced pairs, and non-standard repetition in one place. The trade-off is that the error is reported as non-canonical rather than as a specific grammar violation.

## Tests

```sh
cargo test
```

The test suite covers canonical pairs, invalid symbols, range limits, lowercase input, and error display.

## Limitations

Only the classical range 1..=3999 is supported. The CLI is intentionally small and does not read files or process batches.
