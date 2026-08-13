//! Command line front end for the file mode reporter.

use std::env;
use std::process::ExitCode;

use fmode::error::ModeError;
use fmode::mode::FileMode;

const USAGE: &str = "\
fmode - report and normalize file permission bits

usage:
    fmode <mode> [--umask <mask>] [--check <mode>]

flags:
    --umask <mask>   clear these bits before reporting
    --check <mode>   compare the effective mode with this value
    --help           print this text
";

struct Options {
    mode: String,
    check: Option<String>,
    umask: Option<String>,
}

fn parse_args(args: &[String]) -> Result<Options, ModeError> {
    let mut mode: Option<String> = None;
    let mut check: Option<String> = None;
    let mut umask: Option<String> = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--check" => {
                let value = args
                    .get(index + 1)
                    .ok_or(ModeError::MissingValue { flag: "--check" })?;
                check = Some(value.clone());
                index += 2;
            }
            "--umask" => {
                let value = args
                    .get(index + 1)
                    .ok_or(ModeError::MissingValue { flag: "--umask" })?;
                umask = Some(value.clone());
                index += 2;
            }
            other if other.starts_with('-') => {
                return Err(ModeError::UnknownFlag {
                    flag: other.to_string(),
                });
            }
            other => {
                if mode.replace(other.to_string()).is_some() {
                    return Err(ModeError::UnknownFlag {
                        flag: other.to_string(),
                    });
                }
                index += 1;
            }
        }
    }

    let mode = mode.ok_or(ModeError::MissingMode)?;
    Ok(Options { mode, check, umask })
}

fn run(options: &Options) -> Result<String, ModeError> {
    let requested = FileMode::parse(&options.mode)?;
    let effective = match &options.umask {
        Some(raw) => requested.masked(FileMode::parse(raw)?.bits()),
        None => requested,
    };

    let mut report = format!(
        "mode {} symbolic {} special {}\n",
        effective.octal(),
        effective.symbolic(),
        effective.special_flags()
    );

    if let Some(expected_raw) = &options.check {
        let expected = FileMode::parse(expected_raw)?;
        if expected.bits() != effective.bits() {
            return Err(ModeError::CheckMismatch {
                expected: expected.bits(),
                actual: effective.bits(),
            });
        }
        report.push_str("check ok\n");
    }

    Ok(report)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        eprint!("{}", USAGE);
        return ExitCode::from(2);
    }

    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        print!("{}", USAGE);
        return ExitCode::SUCCESS;
    }

    match parse_args(&args).and_then(|options| run(&options)) {
        Ok(report) => {
            print!("{}", report);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("fmode: {}", error);
            ExitCode::from(2)
        }
    }
}
