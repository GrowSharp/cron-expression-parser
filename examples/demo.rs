use cron_expression_parser::next_occurrence;
use cron_expression_parser::parse;

fn main() {
    let parsed = match parse("* * * * *") {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error while parsing expression: {}.", e);
            return;
        }
    };
    println!(
        "Original expression from parsed object: {}.",
        parsed.original_expression()
    );

    let reference_timestamp: i64 = 1_797_595_620; // 2026-12-18 12:07:00 UTC
    let next_occurrence_result = next_occurrence(&parsed, reference_timestamp);

    match next_occurrence_result {
        Some(next) => println!("Next occurrence: {}.", next),
        None => println!("No next occurrence found."),
    }
}
