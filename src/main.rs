mod format;

use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::process::ExitCode;

use format::{format_record, format_wei, parse_wei};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let first = args.next();
    if first.as_deref() == Some("-h") || first.as_deref() == Some("--help") {
        print_help();
        return ExitCode::SUCCESS;
    }
    if let Some(amount) = first {
        if args.next().is_some() {
            eprintln!("error: expected at most one wei amount");
            return ExitCode::from(2);
        }
        return match parse_wei(&amount) {
            Ok(value) => {
                println!("{}", format_wei(value));
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::from(2)
            }
        };
    }
    read_records()
}

fn read_records() -> ExitCode {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for line in reader.lines() {
        let line = match line {
            Ok(line) => line,
            Err(err) => {
                eprintln!("error: {err}");
                return ExitCode::from(2);
            }
        };
        let text = line.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        match format_record(text) {
            Ok(formatted) => {
                if writeln!(out, "{formatted}").is_err() {
                    return ExitCode::from(2);
                }
            }
            Err(err) => {
                eprintln!("error: {err}: {text}");
                return ExitCode::from(2);
            }
        }
    }
    ExitCode::SUCCESS
}

fn print_help() {
    println!("Usage: weifmt [WEI_AMOUNT]");
    println!("Reads labeled or bare wei amounts from stdin when no argument is given.");
    println!("Examples:");
    println!("  weifmt 1234500000000000000");
    println!("  echo dns-a=1000000000000000000 | weifmt");
}
