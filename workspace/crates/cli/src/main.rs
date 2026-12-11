use std::process::ExitCode;

use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Who to greet
    name: String,
}

fn main() -> ExitCode {
    if let Err(error) = run(&Cli::parse()) {
        eprintln!("error: {error:#}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run(cli: &Cli) -> Result<()> {
    println!("{}", {{crate_name}}_core::greeting(&cli.name));
    Ok(())
}
