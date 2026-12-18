# cron-expression-parser
 
A small Rust library that parses standard 5-field cron expressions and calculates the next time an expression fires.
 
```rust
use cron_expression_parser::{next_occurrence, parse};
 
let expression = parse("*/15 9-17 * * 1-5")?;           // every 15 minutes, 9:00–17:45, Mon–Fri
let next = next_occurrence(&expression, 1_797_595_620); // reference: 2026-12-18 12:07:00 UTC
assert_eq!(next, Some(1_797_596_100));                  // 2026-12-18 12:15:00 UTC
```
 
## Requirements
 
- Rust 1.85 or newer (the crate uses the 2024 edition)
 
## Build, test, run
 
```sh
cargo build
cargo test
cargo run --example demo
```
 
The demo prints the next five occurrences of a few expressions from the current time, an error message for an invalid expression and an expression that never occurs.
 
## Supported syntax
 
An expression has exactly five fields separated by whitespace:
 
```
minute  hour  day-of-month  month  day-of-week
 0-59   0-23      1-31       1-12   0-6 (0 = Sunday)
```
 
| Syntax | Example | Meaning |
|---|---|---|
| Literal | `5` | exactly 5 |
| Wildcard | `*` | every value of the field |
| Range | `1-5` | 1 to 5 inclusive |
| Step | `*/15` | every 15th value, starting at the beginning of the field's range |
| Range with step | `1-30/5` | every 5th value from 1 to 30 |
| List | `1,15,30` | any of the listed values |
 
List elements can be any of the other forms, so `1-5,10,20-30/5` is valid.
 
Day-of-week accepts only `0-6`. Some cron implementations also accept `7` for Sunday; this one rejects it as out of range.
 
## API
 
```rust
pub fn parse(expression: &str) -> Result<CronExpression, CronError>
pub fn next_occurrence(expression: &CronExpression, reference_timestamp: i64) -> Option<i64>
```

`CronExpression` also implements `FromStr`, so an expression can be parsed like any standard type:

```rust
let expression: CronExpression = "*/15 9-17 * * 1-5".parse()?;
```
 
- `parse` validates the expression and returns a `CronExpression`. Each field is available through a read-only getter (`minute()`, `hour()`, `day_of_month()`, `month()`, `day_of_week()`) as a `CronField` with the sorted list of allowed `values()`.
- `next_occurrence` returns the first Unix timestamp (seconds, UTC) strictly after `reference_timestamp` that matches the expression, or `None` if there is none.
- Errors are a `CronError` enum. Every field error says which field failed and why, for example `Invalid hour field: '24' is out of range 0-23.`
 
## Behaviour
 
- **UTC only.** Timestamps are Unix seconds and all calculations are in UTC.
- **Strictly after the reference.** If the reference itself matches, the next match is returned.
- **Minute precision.** Seconds of the reference are ignored, results always fall on a whole minute.
- **Day-of-month and day-of-week** are combined like in classic Linux (Vixie) cron:
  - if at least one of the fields starts with `*`, both must match (AND),
  - if neither field starts with `*`, either one is enough (OR).
 
  So `0 0 13 * 5` fires on every 13th **and** every Friday, while `0 0 13 * *` fires only on the 13th.
- **Months without the requested day are skipped.** `0 0 31 * *` jumps over February, April, June, September and November.
- **Expressions that never occur** (`0 0 30 2 *`, `0 0 31 4,6,9,11 *`) return `None`.
 
## Design decisions
 
### Data model
`CronExpression` has five named fields (`minute`, `hour`, …) instead of a list of fields, so an expression always has exactly one of each and the compiler enforces it. All five use the same `CronField` type, because the syntax is the same for every field; only the allowed range differs, and that comes from `FieldKind`. Values are stored as `u8`, the smallest unsigned type that fits every field, so negative values cannot be represented. Timestamps are `i64` Unix seconds, like `time_t` and `chrono`, which also avoids the year 2038 problem.
 
### Every field is normalized to a list of allowed values
`parse` expands each field into a sorted, deduplicated list of the values it allows: `*/15` becomes `[0, 15, 30, 45]`, `1-5,3` becomes `[1, 2, 3, 4, 5]`. Because of that:
 
- `next_occurrence` has a single code path for every syntax form, it only asks "is this value in the list?",
- lists combining ranges and steps work without extra code,
- all range validation happens in one place, while expanding the field.
 
A bit mask would make the lookup O(1) instead of O(n), but with at most 60 values per field the difference is negligible and a list is easier to read and debug.
 
### Validation: regex for shape, code for rules
A regex checks only the shape of each list element (`*`, `5`, `1-5`, optionally followed by a step such as `/15`). Semantic rules are checked in code so that each has its own, specific error:
 
| Input | Result |
|---|---|
| `60` in minutes, `13` in months, `7` in day-of-week | out of range |
| `300` | out of range (numbers that do not fit `u8` are reported as out of range, not as invalid numbers) |
| `30-10` | reversed range is rejected (no wrap-around) |
| `5/10` | rejected, a step is allowed only after `*` or a range, like in classic cron |
| `*/0`, `*/60` in minutes | step must be between 1 and the field's maximum |
| `1,,2`, `1,` | empty list element |
 
Whitespace between fields is lenient: multiple spaces, tabs and leading or trailing whitespace are accepted.
 
The regex is compiled only once, on first use (`std::sync::LazyLock`), not on every call.
 
Limiting the step to the field's maximum also guarantees that expanding a range can never overflow `u8`.
 
Number parsing errors (`ParseIntError`) are not wrapped as a source of `CronError`. The regex guarantees the text contains only digits, so the only possible parse failure is a number too large for `u8`, and `OutOfRange` already says that, with the field and its allowed range.
 
### `is_wildcard` follows classic cron
A field counts as a wildcard when it starts with `*`, so `*/2` is a wildcard for the day-of-month / day-of-week rule even though it restricts the values. This matches Vixie cron. The flag only decides between AND and OR; the values are always checked.
 
### Date arithmetic with `chrono`
The standard library has no calendar type. Leap years and month lengths are easy to get wrong, so the crate uses [`chrono`](https://crates.io/crates/chrono) instead of hand-written calendar code.
 
### Search algorithm
`next_occurrence` starts one minute after the reference and moves forward from the largest unit to the smallest: if the month does not match, it jumps to the first day of the next month; if the day does not match, to the next day; then the hour; then the minute. Each jump resets the smaller units. This skips large non-matching spans instead of checking every minute. Days are advanced one at a time, so chrono never has to build an invalid date like April 31.
 
All date arithmetic uses chrono's checked operations, so reaching the end of chrono's supported date range returns `None` instead of panicking.
 
### Search limit for expressions that never occur
Some valid expressions can never match (February 30). To avoid an infinite loop, the search stops after `MAX_SEARCH_YEARS = 100` years and returns `None`. The longest real gap between two matches is 40 years (February 29 falling on a specific weekday, because 2100, 2200 and 2300 are not leap years), so 100 years covers every expression that can occur.
 
### `Option` instead of an error for "never occurs"
An expression that never fires is a valid answer ("there is no next time"), not a failure, so `next_occurrence` returns `Option<i64>`. The input has already been validated by `parse`.
 
### Public API
`parse` and `next_occurrence` are free functions taking `&str` and `&CronExpression`, so callers keep ownership and can ask for many occurrences of one parsed expression. The parsed structure is exposed through read-only getters, not public fields, so callers cannot put it into an invalid state. Public types derive `Debug`, `Clone`, `PartialEq` and `Eq`. `CronExpression` implements `FromStr`, the standard way to parse a type from a string, so `.parse()` works as with built-in types; it simply calls `parse`, which stays the main entry point required by the assignment.

### Errors with `thiserror`
`CronError` uses [`thiserror`](https://crates.io/crates/thiserror) to derive `Display` and `std::error::Error`, so each error message is written right next to its variant instead of in a separate hand-written `match`. It is the common choice for error types in libraries; `anyhow` was not used because it erases the concrete error type, and callers of a library should be able to `match` on the error variants.
 
### Project structure
 
```
src/
├── lib.rs          module declarations and the public API (re-exports)
├── error.rs        CronError
├── field.rs        FieldKind, CronField and parsing of a single field
├── expression.rs   CronExpression and parse
└── schedule.rs     next_occurrence
```
 
## Testing
 
Tests are integration tests in `tests/` and use only the public API, the same way a user of the library would:
 
- `tests/parse.rs`: every syntax form with the exact expanded values, whitespace handling, and every kind of invalid input checked against the specific `CronError` variant (and field),
- `tests/next_occurrence.rs`: basic expressions, steps and ranges, lists, rollover across minute/hour/day/month/year, skipping short months, leap years including the 2100 gap, the day-of-month / day-of-week rule and expressions that never occur.
 
Expected timestamps were cross-checked against an independent brute-force calculation that steps minute by minute.
 
Tests are kept explicit and readable rather than heavily deduplicated: each test name describes the behaviour it checks. Parameterized tests with [`rstest`](https://crates.io/crates/rstest) were considered, but the extra dependency would not add much here.
 
## Out of scope
 
Not implemented, as allowed by the assignment. How they would fit into the current design:
 
- **Named days and months (`MON`, `JAN`):** replace names with numbers per list element before the regex check. Only the parser changes, `next_occurrence` stays the same.
- **Special strings (`@daily`, `@hourly`, …):** these are aliases for whole expressions, so they would be replaced at the start of `parse`, before splitting into fields. `@reboot` is not a time and would stay an error.
- **Seconds or year field (6/7-field cron):** a new field in `CronExpression` and one more step in the search. A 6-field expression is ambiguous (seconds first in Quartz, year last elsewhere), so the format would have to be chosen explicitly.
- **Time zones:** the expression describes local time, so it cannot be converted to UTC once, because the UTC offset changes with daylight saving time. The search would run in the local zone (for example with `chrono-tz`) and only the result would be converted to UTC. Skipped and repeated hours during DST changes would need an explicit policy.
 