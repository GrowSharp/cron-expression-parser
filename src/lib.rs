pub struct ParsedExpression {
    original_expression: String,
}

impl ParsedExpression {
    pub fn original_expression(&self) -> &str {
        &self.original_expression
    }
}

//ToDo CronError enum.? instead of plain String
pub fn parse(expression: &str) -> Result<ParsedExpression, String> {
    // return Err("Invalid expression.".to_string());

    let result = ParsedExpression {
        original_expression: expression.to_string(),
    };
    return Ok(result);
}

pub fn next_occurrence(parsed: &ParsedExpression, reference_timestamp: i64) -> Option<i64> {
    return Some(reference_timestamp);
}
