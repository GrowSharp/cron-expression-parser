use std::fmt;

use crate::field::FieldKind;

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
