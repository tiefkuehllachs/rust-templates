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
