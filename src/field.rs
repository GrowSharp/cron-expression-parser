use regex::Regex;
use std::fmt;
use std::sync::LazyLock;

use crate::error::CronError;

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

static FIELD_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\*|[0-9]+|[0-9]+-[0-9]+)(/[0-9]+)?$")
        .expect("field regex is a valid constant pattern")
});

pub(crate) fn parse_field(
    raw_field_value: &str,
    field_kind: FieldKind,
) -> Result<CronField, CronError> {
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
