use chrono::{DateTime, Datelike, Days, Months, TimeDelta, Timelike, Utc};

use crate::expression::CronExpression;

pub fn next_occurrence(
    parsed_expression: &CronExpression,
    reference_timestamp: i64,
) -> Option<i64> {
    const MAX_SEARCH_YEARS: i32 = 100;

    let reference_date_time: DateTime<Utc> = DateTime::from_timestamp(reference_timestamp, 0)?;

    let max_year = reference_date_time.year() + MAX_SEARCH_YEARS;

    let mut result = reference_date_time.checked_add_signed(TimeDelta::minutes(1))?;
    result = result.with_second(0)?;

    let use_and = parsed_expression.day_of_month().is_wildcard()
        || parsed_expression.day_of_week().is_wildcard();

    loop {
        if result.year() > max_year {
            return None;
        }

        let result_month = result.month() as u8;
        if !parsed_expression.month().values().contains(&result_month) {
            result = result.checked_add_months(Months::new(1))?;
            result = result.with_day(1)?.with_hour(0)?.with_minute(0)?;
            continue;
        }

        let result_day_of_week = result.weekday().num_days_from_sunday() as u8;
        let result_day_of_month = result.day() as u8;

        let dom_matches = parsed_expression
            .day_of_month()
            .values()
            .contains(&result_day_of_month);
        let dow_matches = parsed_expression
            .day_of_week()
            .values()
            .contains(&result_day_of_week);

        let day_matches = if use_and {
            dom_matches && dow_matches
        } else {
            dom_matches || dow_matches
        };

        if !day_matches {
            result = result.checked_add_days(Days::new(1))?;
            result = result.with_hour(0)?.with_minute(0)?;
            continue;
        }

        let result_hour = result.hour() as u8;
        if !parsed_expression.hour().values().contains(&result_hour) {
            result = result.checked_add_signed(TimeDelta::hours(1))?;
            result = result.with_minute(0)?;
            continue;
        }

        let result_minute = result.minute() as u8;
        if !parsed_expression.minute().values().contains(&result_minute) {
            result = result.checked_add_signed(TimeDelta::minutes(1))?;
            continue;
        }

        break;
    }

    Some(result.timestamp())
}
