use cron_expression_parser::{CronError, CronExpression, FieldKind, parse};

#[test]
fn parses_literal() {
    let parsed = parse("5 * * * *").expect("expression should be valid");
    assert_eq!(parsed.minute().values(), [5]);
}

#[test]
fn parses_wildcard_as_full_range() {
    let parsed = parse("* * * * *").expect("expression should be valid");
    assert_eq!(parsed.minute().values(), (0..=59).collect::<Vec<u8>>());
    assert_eq!(parsed.hour().values(), (0..=23).collect::<Vec<u8>>());
    assert_eq!(
        parsed.day_of_month().values(),
        (1..=31).collect::<Vec<u8>>()
    );
    assert_eq!(parsed.month().values(), (1..=12).collect::<Vec<u8>>());
    assert_eq!(parsed.day_of_week().values(), (0..=6).collect::<Vec<u8>>());
}

#[test]
fn parses_range() {
    let parsed = parse("1-5 * * * *").expect("expression should be valid");
    assert_eq!(parsed.minute().values(), [1, 2, 3, 4, 5]);
}

#[test]
fn parses_step() {
    let parsed = parse("*/15 * * * *").expect("expression should be valid");
    assert_eq!(parsed.minute().values(), [0, 15, 30, 45]);
}

#[test]
fn step_starts_at_beginning_of_field_range() {
    let parsed = parse("0 0 */10 * *").expect("expression should be valid");
    assert_eq!(parsed.day_of_month().values(), [1, 11, 21, 31]);
}

#[test]
fn parses_range_with_step() {
    let parsed = parse("1-30/5 * * * *").expect("expression should be valid");
    assert_eq!(parsed.minute().values(), [1, 6, 11, 16, 21, 26]);
}

#[test]
fn parses_list() {
    let parsed = parse("1,15,30 * * * *").expect("expression should be valid");
    assert_eq!(parsed.minute().values(), [1, 15, 30]);
}

#[test]
fn parses_list_with_ranges_and_steps() {
    let parsed = parse("1-5,10,20-30/5 * * * *").expect("expression should be valid");
    assert_eq!(parsed.minute().values(), [1, 2, 3, 4, 5, 10, 20, 25, 30]);
}

#[test]
fn list_values_are_sorted_and_deduplicated() {
    let parsed = parse("30,1-5,3 * * * *").expect("expression should be valid");
    assert_eq!(parsed.minute().values(), [1, 2, 3, 4, 5, 30]);
}

#[test]
fn parses_all_five_fields() {
    let parsed = parse("30 9-17/4 1,15 */6 1-5").expect("expression should be valid");
    assert_eq!(parsed.minute().values(), [30]);
    assert_eq!(parsed.hour().values(), [9, 13, 17]);
    assert_eq!(parsed.day_of_month().values(), [1, 15]);
    assert_eq!(parsed.month().values(), [1, 7]);
    assert_eq!(parsed.day_of_week().values(), [1, 2, 3, 4, 5]);
}

#[test]
fn field_starting_with_asterisk_is_wildcard() {
    let parsed = parse("* */15 1-5 5 */2,3").expect("expression should be valid");
    assert!(parsed.minute().is_wildcard());
    assert!(parsed.hour().is_wildcard());
    assert!(!parsed.day_of_month().is_wildcard());
    assert!(!parsed.month().is_wildcard());
    assert!(parsed.day_of_week().is_wildcard());
}

#[test]
fn accepts_extra_whitespace() {
    let parsed = parse("  0   0\t* *  * ").expect("expression should be valid");
    assert_eq!(parsed.minute().values(), [0]);
    assert_eq!(parsed.hour().values(), [0]);
}

#[test]
fn keeps_original_expression() {
    let parsed = parse("0 0 13 * *").expect("expression should be valid");
    assert_eq!(parsed.original_expression(), "0 0 13 * *");
}

#[test]
fn rejects_wrong_field_count() {
    assert!(matches!(parse(""), Err(CronError::WrongFieldCount(0))));
    assert!(matches!(parse("* * *"), Err(CronError::WrongFieldCount(3))));
    assert!(matches!(
        parse("* * * * * *"),
        Err(CronError::WrongFieldCount(6))
    ));
}

#[test]
fn rejects_values_out_of_range() {
    let cases = [
        ("60 * * * *", FieldKind::Minute),
        ("0 24 * * *", FieldKind::Hour),
        ("0 0 0 * *", FieldKind::DayOfMonth),
        ("0 0 32 * *", FieldKind::DayOfMonth),
        ("0 0 * 0 *", FieldKind::Month),
        ("0 0 * 13 *", FieldKind::Month),
        ("0 0 * * 7", FieldKind::DayOfWeek),
        ("300 * * * *", FieldKind::Minute),
        ("0 0 1,32 * *", FieldKind::DayOfMonth),
        ("1-60 * * * *", FieldKind::Minute),
    ];

    for (expression, expected_field) in cases {
        match parse(expression) {
            Err(CronError::OutOfRange { field, .. }) => {
                assert_eq!(field, expected_field, "wrong field for '{}'", expression)
            }
            other => panic!("expected OutOfRange for '{}', got {:?}", expression, other),
        }
    }
}

#[test]
fn rejects_invalid_syntax() {
    for expression in [
        "abc * * * *",
        "-1 * * * *",
        "1- * * * *",
        "*-5 * * * *",
        "*/ * * * *",
    ] {
        assert!(
            matches!(parse(expression), Err(CronError::InvalidSyntax { .. })),
            "expected InvalidSyntax for '{}', got {:?}",
            expression,
            parse(expression)
        );
    }
}

#[test]
fn rejects_empty_list_value() {
    for expression in ["1,,2 * * * *", "1, * * * *", ",1 * * * *"] {
        assert!(
            matches!(parse(expression), Err(CronError::EmptyValue { .. })),
            "expected EmptyValue for '{}', got {:?}",
            expression,
            parse(expression)
        );
    }
}

#[test]
fn rejects_reversed_range() {
    assert!(matches!(
        parse("30-10 * * * *"),
        Err(CronError::InvalidRange { .. })
    ));
}

#[test]
fn rejects_step_after_single_number() {
    assert!(matches!(
        parse("5/10 * * * *"),
        Err(CronError::StepWithoutRange { .. })
    ));
}

#[test]
fn rejects_invalid_step() {
    for expression in [
        "*/0 * * * *",
        "*/60 * * * *",
        "0 0 * * */7",
        "*/999 * * * *",
    ] {
        assert!(
            matches!(parse(expression), Err(CronError::InvalidStep { .. })),
            "expected InvalidStep for '{}', got {:?}",
            expression,
            parse(expression)
        );
    }
}

#[test]
fn parses_with_from_str() {
    let parsed: CronExpression = "*/15 * * * *".parse().expect("expression should be valid");
    assert_eq!(
        parsed,
        parse("*/15 * * * *").expect("expression should be valid")
    );
}

#[test]
fn from_str_returns_the_same_error_as_parse() {
    let result: Result<CronExpression, CronError> = "60 * * * *".parse();
    assert_eq!(result.unwrap_err(), parse("60 * * * *").unwrap_err());
}

#[test]
fn error_messages() {
    assert_eq!(
        parse("* * *").unwrap_err().to_string(),
        "Expression must contain exactly 5 fields, got 3."
    );
    assert_eq!(
        parse("0 24 * * *").unwrap_err().to_string(),
        "Invalid hour field: '24' is out of range 0-23."
    );
    assert_eq!(
        parse("5/10 * * * *").unwrap_err().to_string(),
        "Invalid minute field: step in '5/10' is allowed only after '*' or a range."
    );
}
