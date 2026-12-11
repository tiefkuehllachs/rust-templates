use anyhow::Result;

#[derive(clap::Args)]
pub struct Args {
    /// Who to greet
    #[arg(default_value = "world")]
    name: String,
    /// Greet in capital letters
    #[arg(short, long)]
    shout: bool,
}

pub fn run(args: &Args) -> Result<()> {
    println!("{}", greeting(&args.name, args.shout));
    Ok(())
}

fn greeting(name: &str, shout: bool) -> String {
    let text = format!("Hello, {name}!");
    if shout { text.to_uppercase() } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_by_name() {
        assert_eq!(greeting("Ada", false), "Hello, Ada!");
    }

    #[test]
    fn shouts() {
        assert_eq!(greeting("Ada", true), "HELLO, ADA!");
    }
}
