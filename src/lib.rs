use regex::Regex;

#[derive(Debug)]
enum FieldKind {
    Minute,
    Hour,
    DayOfMonth,
    Month,
    DayOfWeek,
}

#[derive(Debug)]
pub struct CronField {
    raw: String,
    values: Vec<u8>,
    is_wildcard: bool,
}

#[derive(Debug)]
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

//ToDo ?CronError? instead of plain String
//ToDo support ranges and combination
//ToDo GeneratedRegex.? LazyLock.?
//ToDo disallow 5/10 → steps only after * or range
pub fn parse(expression: &str) -> Result<CronExpression, String> {
    let fields: Vec<&str> = expression.split_whitespace().collect();

    if fields.len() != 5 {
        return Err("Invalid expression. Expression must contain exactly 5 fields.".to_string());
    }

    let result = CronExpression {
        original_expression: expression.to_string(),
        minute: parse_field(fields[0], FieldKind::Minute)?,
        hour: parse_field(fields[1], FieldKind::Hour)?,
        day_of_month: parse_field(fields[2], FieldKind::DayOfMonth)?,
        month: parse_field(fields[3], FieldKind::Month)?,
        day_of_week: parse_field(fields[4], FieldKind::DayOfWeek)?,
    };
    return Ok(result);
}

fn parse_field(raw_field_value: &str, field_kind: FieldKind) -> Result<CronField, String> {
    let (min, max) = field_kind.range();

    // "*", "5", "1-5", "*/15", "1-30/5"
    let regex = Regex::new(r"^(\*|[0-9]+|[0-9]+-[0-9]+)(/[0-9]+)?$").unwrap();
    if !regex.is_match(raw_field_value) {
        return Err(format!("Invalid field '{}'.", raw_field_value));
    }

    let (range_part, step_part) = match raw_field_value.split_once('/') {
        Some((range, step)) => (range, Some(step)),
        None => (raw_field_value, None),
    };

    let (start, end) = if range_part.eq("*") {
        (min, max)
    } else if let Some((from, to)) = range_part.split_once('-') {
        (parse_number(from)?, parse_number(to)?)
    } else {
        let value = parse_number(range_part)?;
        (value, value)
    };

    if start < min || end > max || start > end {
        return Err(format!(
            "Field '{}' is out of range {}-{}.",
            raw_field_value, min, max
        ));
    }

    let step = match step_part {
        Some(step) => parse_number(step)?,
        None => 1,
    };
    if step == 0 || step > max {
        return Err(format!(
            "Step in '{}' must be between 1 and {}.",
            raw_field_value, max
        ));
    };

    let mut values: Vec<u8> = Vec::new();
    let mut i = start;
    while i <= end {
        values.push(i);
        i += step;
    }

    let result = CronField {
        raw: raw_field_value.to_string(),
        is_wildcard: raw_field_value.starts_with('*'),
        values: values,
    };
    return Ok(result);
}

fn parse_number(text: &str) -> Result<u8, String> {
    text.parse::<u8>()
        .map_err(|_| format!("Invalid number '{}'.", text))
}

pub fn next_occurrence(parsed: &CronExpression, reference_timestamp: i64) -> Option<i64> {
    return Some(reference_timestamp);
}
