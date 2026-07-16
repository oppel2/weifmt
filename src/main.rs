mod format;

use std::env;
use std::process::ExitCode;

use format::{format_wei, parse_wei};

const USAGE: &str = r#"Usage: weifmt <wei>

Format a non-negative wei amount as an exact ether string.

Arguments:
  <wei>          Unsigned integer amount in wei

Options:
  -h, --help     Print this help text
  -V, --version  Print the version
"#;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);

    let Some(first) = args.next() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };

    if args.next().is_some() {
        eprintln!("expected exactly one wei amount");
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }

    match first.as_str() {
        "-h" | "--help" => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        "-V" | "--version" => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        value if value.starts_with('-') => {
            eprintln!("unknown flag: {value}");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
        value => match parse_wei(value) {
            Ok(wei) => {
                println!("{}", format_wei(wei));
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::from(1)
            }
        },
    }
}
