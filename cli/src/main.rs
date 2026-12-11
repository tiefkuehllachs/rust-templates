{% if subcommands -%}
mod commands;

use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// One variant per command. Its arguments and `run` live in `src/commands/<name>.rs`.
#[derive(Subcommand)]
enum Command {
    /// Print a greeting
    Greet(commands::greet::Args),
    /// Count the lines and words of a file
    Count(commands::count::Args),
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Greet(args) => commands::greet::run(&args),
        Command::Count(args) => commands::count::run(&args),
    };
    if let Err(error) = result {
        eprintln!("error: {error:#}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn arguments_are_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn parses_a_command() {
        let cli = Cli::try_parse_from(["app", "greet", "Ada"]).unwrap();
        assert!(matches!(cli.command, Command::Greet(_)));
    }
}
{% else -%}
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::Parser;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// File to read
    file: PathBuf,
    /// Print only the number of lines
    #[arg(short, long)]
    lines: bool,
    /// Print only the number of words
    #[arg(short, long)]
    words: bool,
}

fn main() -> ExitCode {
    if let Err(error) = run(&Cli::parse()) {
        eprintln!("error: {error:#}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run(cli: &Cli) -> Result<()> {
    let text = fs::read_to_string(&cli.file)
        .with_context(|| format!("cannot read {}", cli.file.display()))?;
    println!("{}", report(&text, cli.lines, cli.words));
    Ok(())
}

/// Counts the lines and words of `text`; the flags pick what to show (none = both).
fn report(text: &str, lines: bool, words: bool) -> String {
    let line_count = text.lines().count();
    let word_count = text.split_whitespace().count();
    match (lines, words) {
        (true, false) => line_count.to_string(),
        (false, true) => word_count.to_string(),
        _ => format!("{line_count} lines, {word_count} words"),
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn arguments_are_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn reports_both_counts_by_default() {
        assert_eq!(report("one two\nthree\n", false, false), "2 lines, 3 words");
    }

    #[test]
    fn flags_pick_one_count() {
        assert_eq!(report("one two\nthree\n", true, false), "2");
        assert_eq!(report("one two\nthree\n", false, true), "3");
    }

    #[test]
    fn missing_file_is_an_error() {
        let cli = Cli::try_parse_from(["app", "does-not-exist.txt"]).unwrap();
        assert!(run(&cli).is_err());
    }
}
{% endif -%}
