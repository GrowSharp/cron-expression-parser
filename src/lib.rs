use chrono::{DateTime, Datelike, Days, Months, TimeDelta, Timelike, Utc};
use regex::Regex;
use std::fmt;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Minute,
    Hour,
    DayOfMonth,
    Month,
    DayOfWeek,
}

impl FieldKind {
    fn range(&self) -> (u8, u8) {
        match self {
            FieldKind::Minute => (0, 59),
            FieldKind::Hour => (0, 23),
            FieldKind::DayOfMonth => (1, 31),
            FieldKind::Month => (1, 12),
            FieldKind::DayOfWeek => (0, 6),
        }
    }
}

impl fmt::Display for FieldKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = match self {
            FieldKind::Minute => "minute",
            FieldKind::Hour => "hour",
            FieldKind::DayOfMonth => "day-of-month",
            FieldKind::Month => "month",
            FieldKind::DayOfWeek => "day-of-week",
        };
        write!(f, "{}", name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronField {
    raw: String,
    values: Vec<u8>,
    is_wildcard: bool,
}

impl CronField {
    pub fn raw(&self) -> &str {
        &self.raw
    }
    pub fn values(&self) -> &[u8] {
        &self.values
    }
    pub fn is_wildcard(&self) -> bool {
        self.is_wildcard
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronExpression {
    original_expression: String,
    minute: CronField,
    hour: CronField,
    day_of_month: CronField,
    month: CronField,
    day_of_week: CronField,
}

impl CronExpression {
    pub fn original_expression(&self) -> &str {
        &self.original_expression
    }
    pub fn minute(&self) -> &CronField {
        &self.minute
    }
    pub fn hour(&self) -> &CronField {
        &self.hour
    }
    pub fn day_of_month(&self) -> &CronField {
        &self.day_of_month
    }
    pub fn month(&self) -> &CronField {
        &self.month
    }
    pub fn day_of_week(&self) -> &CronField {
        &self.day_of_week
    }
}

static FIELD_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\*|[0-9]+|[0-9]+-[0-9]+)(/[0-9]+)?$")
        .expect("field regex is a valid constant pattern")
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CronError {
    WrongFieldCount(usize),
    EmptyValue {
        field: FieldKind,
    },
    InvalidSyntax {
        field: FieldKind,
        value: String,
    },
    OutOfRange {
        field: FieldKind,
        value: String,
        min: u8,
        max: u8,
    },
    InvalidRange {
        field: FieldKind,
        value: String,
    },
    StepWithoutRange {
        field: FieldKind,
        value: String,
    },
    InvalidStep {
        field: FieldKind,
        value: String,
        max: u8,
    },
}

impl fmt::Display for CronError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CronError::WrongFieldCount(count) => {
                write!(
                    f,
                    "Expression must contain exactly 5 fields, got {}.",
                    count
                )
            }
            CronError::EmptyValue { field } => {
                write!(f, "Invalid {} field: empty value in list.", field)
            }
            CronError::InvalidSyntax { field, value } => {
                write!(
                    f,
                    "Invalid {} field: '{}' is not a valid value.",
                    field, value
                )
            }
            CronError::OutOfRange {
                field,
                value,
                min,
                max,
            } => write!(
                f,
                "Invalid {} field: '{}' is out of range {}-{}.",
                field, value, min, max
            ),
            CronError::InvalidRange { field, value } => write!(
                f,
                "Invalid {} field: range '{}' starts after it ends.",
                field, value
            ),
            CronError::StepWithoutRange { field, value } => write!(
                f,
                "Invalid {} field: step in '{}' is allowed only after '*' or a range.",
                field, value
            ),
            CronError::InvalidStep { field, value, max } => write!(
                f,
                "Invalid {} field: step in '{}' must be between 1 and {}.",
                field, value, max
            ),
        }
    }
}

impl std::error::Error for CronError {}

pub fn parse(expression: &str) -> Result<CronExpression, CronError> {
    let fields: Vec<&str> = expression.split_whitespace().collect();

    let field_count = fields.len();
    if field_count != 5 {
        return Err(CronError::WrongFieldCount(field_count));
    }

    let result = CronExpression {
        original_expression: expression.to_string(),
        minute: parse_field(fields[0], FieldKind::Minute)?,
        hour: parse_field(fields[1], FieldKind::Hour)?,
        day_of_month: parse_field(fields[2], FieldKind::DayOfMonth)?,
        month: parse_field(fields[3], FieldKind::Month)?,
        day_of_week: parse_field(fields[4], FieldKind::DayOfWeek)?,
    };
    Ok(result)
}

fn parse_field(raw_field_value: &str, field_kind: FieldKind) -> Result<CronField, CronError> {
    let mut values: Vec<u8> = Vec::new();

    for item in raw_field_value.split(',') {
        let item_values = parse_item(item, field_kind)?;
        values.extend(item_values);
    }

    values.sort();
    values.dedup();

    let result = CronField {
        raw: raw_field_value.to_string(),
        is_wildcard: raw_field_value.starts_with('*'),
        values,
    };

    Ok(result)
}

fn parse_item(item: &str, field_kind: FieldKind) -> Result<Vec<u8>, CronError> {
    let (min, max) = field_kind.range();

    if item.is_empty() {
        return Err(CronError::EmptyValue { field: field_kind });
    }

    if !FIELD_REGEX.is_match(item) {
        return Err(CronError::InvalidSyntax {
            field: field_kind,
            value: item.to_string(),
        });
    }

    let (range_part, step_part) = match item.split_once('/') {
        Some((range, step)) => (range, Some(step)),
        None => (item, None),
    };

    if step_part.is_some() && range_part != "*" && !range_part.contains('-') {
        return Err(CronError::StepWithoutRange {
            field: field_kind,
            value: item.to_string(),
        });
    }

    let (start, end) = if range_part == "*" {
        (min, max)
    } else if let Some((from, to)) = range_part.split_once('-') {
        (parse_value(from, field_kind)?, parse_value(to, field_kind)?)
    } else {
        let value = parse_value(range_part, field_kind)?;
        (value, value)
    };

    if start > end {
        return Err(CronError::InvalidRange {
            field: field_kind,
            value: item.to_string(),
        });
    }

    let step = match step_part {
        Some(step_text) => parse_step(step_text, item, field_kind)?,
        None => 1,
    };

    let mut values: Vec<u8> = Vec::new();
    let mut i = start;
    while i <= end {
        values.push(i);
        i += step;
    }

    Ok(values)
}

fn parse_digits(text: &str) -> Option<u8> {
    text.parse::<u8>().ok()
}

fn parse_value(text: &str, field_kind: FieldKind) -> Result<u8, CronError> {
    let (min, max) = field_kind.range();

    match parse_digits(text) {
        Some(value) if value >= min && value <= max => Ok(value),
        _ => Err(CronError::OutOfRange {
            field: field_kind,
            value: text.to_string(),
            min,
            max,
        }),
    }
}

fn parse_step(text: &str, item: &str, field_kind: FieldKind) -> Result<u8, CronError> {
    let (_, max) = field_kind.range();

    match parse_digits(text) {
        Some(step) if step >= 1 && step <= max => Ok(step),
        _ => Err(CronError::InvalidStep {
            field: field_kind,
            value: item.to_string(),
            max,
        }),
    }
}

pub fn next_occurrence(
    parsed_expression: &CronExpression,
    reference_timestamp: i64,
) -> Option<i64> {
    const MAX_SEARCH_YEARS: i32 = 100;

    let reference_date_time: DateTime<Utc> = DateTime::from_timestamp(reference_timestamp, 0)?;

    let max_year = reference_date_time.year() + MAX_SEARCH_YEARS;

    let mut result = reference_date_time.checked_add_signed(TimeDelta::minutes(1))?;
    result = result.with_second(0)?;

    let use_and =
        parsed_expression.day_of_month.is_wildcard || parsed_expression.day_of_week.is_wildcard;

    loop {
        if result.year() > max_year {
            return None;
        }

        let result_month = result.month() as u8;
        if !parsed_expression.month.values.contains(&result_month) {
            result = result.checked_add_months(Months::new(1))?;
            result = result.with_day(1)?.with_hour(0)?.with_minute(0)?;
            continue;
        }

        let result_day_of_week = result.weekday().num_days_from_sunday() as u8;
        let result_day_of_month = result.day() as u8;

        let dom_matches = parsed_expression
            .day_of_month
            .values
            .contains(&result_day_of_month);
        let dow_matches = parsed_expression
            .day_of_week
            .values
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
        if !parsed_expression.hour.values.contains(&result_hour) {
            result = result.checked_add_signed(TimeDelta::hours(1))?;
            result = result.with_minute(0)?;
            continue;
        }

        let result_minute = result.minute() as u8;
        if !parsed_expression.minute.values.contains(&result_minute) {
            result = result.checked_add_signed(TimeDelta::minutes(1))?;
            continue;
        }

        break;
    }

    Some(result.timestamp())
}
