use cron_expression_parser::{next_occurrence, parse};

// 2026-12-18 12:07:00 UTC, Friday
const REFERENCE: i64 = 1_797_595_620;

fn assert_cases(cases: &[(&str, i64, Option<i64>)]) {
    for (expression, reference, expected) in cases {
        let parsed = parse(expression).expect("expression should be valid");
        let actual = next_occurrence(&parsed, *reference);
        assert_eq!(
            actual, *expected,
            "'{}' from reference {}",
            expression, reference
        );
    }
}

#[test]
fn basic_expressions() {
    assert_cases(&[
        ("* * * * *", REFERENCE, Some(1_797_595_680)), // 2026-12-18 12:08 Fri
        ("0 0 * * *", REFERENCE, Some(1_797_638_400)), // 2026-12-19 00:00 Sat
        ("30 8 * * 1", REFERENCE, Some(1_797_841_800)), // 2026-12-21 08:30 Mon
        ("10 * * * *", REFERENCE, Some(1_797_595_800)), // 2026-12-18 12:10 Fri
        ("0 * * * *", REFERENCE, Some(1_797_598_800)), // 2026-12-18 13:00 Fri
        ("30 14 * * *", REFERENCE, Some(1_797_604_200)), // 2026-12-18 14:30 Fri
        ("0 9 * * *", REFERENCE, Some(1_797_670_800)), // 2026-12-19 09:00 Sat
    ]);
}

#[test]
fn steps_and_ranges() {
    assert_cases(&[
        ("*/15 * * * *", REFERENCE, Some(1_797_596_100)), // 2026-12-18 12:15 Fri
        ("0 9-17/2 * * *", REFERENCE, Some(1_797_598_800)), // 2026-12-18 13:00 Fri
        ("0 */2 * * *", REFERENCE, Some(1_797_602_400)),  // 2026-12-18 14:00 Fri
        ("0 0 1 */2 *", REFERENCE, Some(1_798_761_600)),  // 2027-01-01 00:00 Fri
    ]);
}

#[test]
fn lists() {
    assert_cases(&[
        ("5,35 * * * *", REFERENCE, Some(1_797_597_300)), // 2026-12-18 12:35 Fri
        ("1-5,10,20-30/5 * * * *", REFERENCE, Some(1_797_595_800)), // 2026-12-18 12:10 Fri
        ("*/20,5 * * * *", REFERENCE, Some(1_797_596_400)), // 2026-12-18 12:20 Fri
        ("0 0 1,15 * *", REFERENCE, Some(1_798_761_600)), // 2027-01-01 00:00 Fri
        ("0 12 * * 1-5", REFERENCE, Some(1_797_854_400)), // 2026-12-21 12:00 Mon
    ]);
}

#[test]
fn result_is_strictly_after_reference() {
    assert_cases(&[
        // 2026-12-18 12:00:00 matches, so the next one is the following day
        ("0 12 * * *", 1_797_595_200, Some(1_797_681_600)), // 2026-12-19 12:00 Sat
    ]);
}

#[test]
fn seconds_in_reference_are_ignored() {
    assert_cases(&[
        // 2026-12-18 12:07:15 -> 12:08:00
        ("* * * * *", 1_797_595_635, Some(1_797_595_680)),
    ]);
}

#[test]
fn rollover_across_field_boundaries() {
    assert_cases(&[
        // 2026-12-31 23:59 -> 2027-01-01 00:00 (minute, hour, day, month and year at once)
        ("* * * * *", 1_798_761_540, Some(1_798_761_600)),
        // 2026-11-30 23:59 -> 2026-12-01 00:00
        ("0 0 1 * *", 1_796_083_140, Some(1_796_083_200)),
        // 2026-12-31 12:00 -> 2027-01-01 00:00
        ("0 0 1 1 *", 1_798_718_400, Some(1_798_761_600)),
        // 2026-12-18 -> 2027-06-01 00:00
        ("0 0 * 6 *", REFERENCE, Some(1_811_808_000)),
    ]);
}

#[test]
fn day_of_month_overflow_skips_short_months() {
    assert_cases(&[
        // 2027-01-31 12:00 -> 2027-03-31 (February skipped)
        ("0 0 31 * *", 1_801_396_800, Some(1_806_451_200)),
        // 2027-04-01 -> 2027-05-31 (April skipped)
        ("0 0 31 * *", 1_806_537_600, Some(1_811_721_600)),
    ]);
}

#[test]
fn leap_years() {
    assert_cases(&[
        // 2026-12-18 -> 2028-02-29
        ("0 0 29 2 *", REFERENCE, Some(1_835_395_200)),
        // 2096-03-01 -> 2104-02-29 (2100 is not a leap year)
        ("0 0 29 2 *", 3_981_398_400, Some(4_233_686_400)),
    ]);
}

#[test]
fn day_of_week() {
    assert_cases(&[
        ("0 0 * * 0", REFERENCE, Some(1_797_724_800)), // Sunday 2026-12-20 00:00
    ]);
}

#[test]
fn day_of_month_and_day_of_week_use_and_when_one_starts_with_asterisk() {
    assert_cases(&[
        ("0 0 13 * *", REFERENCE, Some(1_799_798_400)), // 2027-01-13 00:00 Wed
        ("0 0 * * 5", REFERENCE, Some(1_798_156_800)),  // 2026-12-25 00:00 Fri
        ("0 0 */2 * 2", REFERENCE, Some(1_798_502_400)), // odd day and Tuesday: 2026-12-29
        ("0 0 29 2 */6", REFERENCE, Some(1_961_625_600)), // Feb 29 on Sat/Sun: 2032-02-29 Sun
    ]);
}

#[test]
fn day_of_month_and_day_of_week_use_or_when_both_are_restricted() {
    assert_cases(&[
        ("0 0 13 * 5", REFERENCE, Some(1_798_156_800)), // Friday 2026-12-25 comes before the 13th
        ("0 0 1-7 * 1", REFERENCE, Some(1_797_811_200)), // Monday 2026-12-21 comes before the 1st
        ("0 0 30 2 1", REFERENCE, Some(1_801_440_000)), // no Feb 30, but Monday 2027-02-01 exists
    ]);
}

#[test]
fn never_occurring_expressions_return_none() {
    assert_cases(&[
        ("0 0 30 2 *", REFERENCE, None),
        ("0 0 31 2 *", REFERENCE, None),
        ("0 0 31 4,6,9,11 *", REFERENCE, None),
    ]);
}
