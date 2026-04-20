use std::env;
use std::process::ExitCode;

use roman_core::{int_to_roman, roman_to_int};

fn usage() -> String {
    "usage: roman <value> --to int|roman\n\nexamples:\n  roman MCMXCIV --to int\n  roman 1994 --to roman".to_string()
}

fn run(args: Vec<String>) -> Result<String, String> {
    let mut value: Option<String> = None;
    let mut target: Option<String> = None;
    let mut index = 0usize;

    while index < args.len() {
        match args[index].as_str() {
            "--to" => {
                index += 1;
                if index >= args.len() {
                    return Err("--to requires int or roman".to_string());
                }
                target = Some(args[index].clone());
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown flag: {flag}"));
            }
            item => {
                if value.is_some() {
                    return Err("expected exactly one value".to_string());
                }
                value = Some(item.to_string());
            }
        }
        index += 1;
    }

    let value = value.ok_or_else(|| "missing value".to_string())?;
    let target = target.ok_or_else(|| "missing --to int|roman".to_string())?;

    match target.as_str() {
        "int" => roman_to_int(&value)
            .map(|number| number.to_string())
            .map_err(|error| error.to_string()),
        "roman" => value
            .parse::<u32>()
            .map_err(|_| format!("not an integer: {value}"))
            .and_then(|number| int_to_roman(number).map_err(|error| error.to_string())),
        other => Err(format!("unsupported target: {other} (use int or roman)")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("{}", usage());
        return ExitCode::SUCCESS;
    }

    match run(args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("{}", usage());
            ExitCode::from(2)
        }
    }
}
