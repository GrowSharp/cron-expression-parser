use chrono::{DateTime, Utc};
use cron_expression_parser::{next_occurrence, parse};

fn main() {
    let now = Utc::now().timestamp();

    for expression in ["*/15 9-17 * * 1-5", "0 0 31 * *", "0 0 13 * 5"] {
        print_next_occurrences(expression, now, 5);
    }

    print_next_occurrences("60 * * * *", now, 5);
    print_next_occurrences("0 0 30 2 *", now, 5);
}

fn print_next_occurrences(expression: &str, reference: i64, count: usize) {
    println!("{}", expression);

    let parsed = match parse(expression) {
        Ok(parsed) => parsed,
        Err(error) => {
            println!("  error: {}\n", error);
            return;
        }
    };

    let mut current = reference;
    for _ in 0..count {
        match next_occurrence(&parsed, current) {
            Some(next) => {
                println!("  {}", format_timestamp(next));
                current = next;
            }
            None => {
                println!("  never occurs");
                break;
            }
        }
    }
    println!();
}

fn format_timestamp(timestamp: i64) -> String {
    match DateTime::<Utc>::from_timestamp(timestamp, 0) {
        Some(date_time) => date_time.format("%Y-%m-%d %H:%M %a UTC").to_string(),
        None => timestamp.to_string(),
    }
}
