# {{project-name}}

{{description}}

## Commands

```
cargo run -- --help    run (arguments after --)
cargo test             tests
cargo clippy           lints
cargo fmt              format
```
{% if subcommands %}
## Adding a command

Add a module in `src/commands/` with an `Args` struct and a `run` function, list it in
`src/commands/mod.rs`, and give it one variant in the `Command` enum and one arm in the `match` in
`src/main.rs`.
{% endif %}