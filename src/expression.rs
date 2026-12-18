use std::str::FromStr;

use crate::error::CronError;
use crate::field::{CronField, FieldKind, parse_field};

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

impl FromStr for CronExpression {
    type Err = CronError;

    fn from_str(expression: &str) -> Result<Self, Self::Err> {
        parse(expression)
    }
}
