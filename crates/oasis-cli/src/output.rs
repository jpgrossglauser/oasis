//! Terminal output helpers — consistent, coloured status messages.
#![allow(dead_code)]

use colored::Colorize;

pub fn ok(msg: &str) {
    println!("{} {}", "✓".green().bold(), msg);
}

pub fn info(msg: &str) {
    println!("{} {}", "·".cyan(), msg);
}

pub fn warn(msg: &str) {
    eprintln!("{} {}", "!".yellow().bold(), msg);
}

pub fn err(msg: &str) {
    eprintln!("{} {}", "✗".red().bold(), msg);
}

pub fn json(value: &serde_json::Value) {
    println!("{}", serde_json::to_string_pretty(value).unwrap_or_default());
}

pub fn kv(key: &str, value: &str) {
    println!("{}: {}", key.bold(), value);
}

pub fn header(title: &str) {
    println!("\n{}", title.bold().underline());
}
