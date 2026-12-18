use thiserror::Error;

use crate::field::FieldKind;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CronError {
    #[error("Expression must contain exactly 5 fields, got {0}.")]
    WrongFieldCount(usize),

    #[error("Invalid {field} field: empty value in list.")]
    EmptyValue { field: FieldKind },

    #[error("Invalid {field} field: '{value}' is not a valid value.")]
    InvalidSyntax { field: FieldKind, value: String },

    #[error("Invalid {field} field: '{value}' is out of range {min}-{max}.")]
    OutOfRange {
        field: FieldKind,
        value: String,
        min: u8,
        max: u8,
    },

    #[error("Invalid {field} field: range '{value}' starts after it ends.")]
    InvalidRange { field: FieldKind, value: String },

    #[error("Invalid {field} field: step in '{value}' is allowed only after '*' or a range.")]
    StepWithoutRange { field: FieldKind, value: String },

    #[error("Invalid {field} field: step in '{value}' must be between 1 and {max}.")]
    InvalidStep {
        field: FieldKind,
        value: String,
        max: u8,
    },
}
