use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};

#[derive(clap::Args)]
pub struct Args {
    /// File to read
    file: PathBuf,
}

pub fn run(args: &Args) -> Result<()> {
    let text = fs::read_to_string(&args.file)
        .with_context(|| format!("cannot read {}", args.file.display()))?;
    let counts = Counts::of(&text);
    println!("{} lines, {} words", counts.lines, counts.words);
    Ok(())
}

#[derive(Debug, PartialEq)]
struct Counts {
    lines: usize,
    words: usize,
}

impl Counts {
    fn of(text: &str) -> Self {
        Self { lines: text.lines().count(), words: text.split_whitespace().count() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_lines_and_words() {
        assert_eq!(Counts::of("one two\nthree\n"), Counts { lines: 2, words: 3 });
    }

    #[test]
    fn missing_file_is_an_error() {
        let args = Args { file: PathBuf::from("does-not-exist.txt") };
        assert!(run(&args).is_err());
    }
}
