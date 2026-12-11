# rust-templates

[cargo-generate](https://github.com/cargo-generate/cargo-generate) templates for new Rust projects:

| Template | What you get |
|---|---|
| `cli` | command line tool with clap and anyhow, optionally with subcommands |
| `egui-app` | desktop app with eframe/egui, optionally with a settings file |
| `plugin` | VST3/CLAP audio plugin with nih-plug and a small egui editor |
| `lib` | library crate with doc comments and tests |

Every project starts with a README, `rustfmt.toml`, `rust-toolchain.toml` (stable) and a set of
clippy lints in `Cargo.toml`.

## Use

```
cargo install cargo-generate
cargo generate tiefkuehllachs/rust-templates
```

It asks which template, the project name, a one-line description and the template's options.
To pick a template directly: `cargo generate tiefkuehllachs/rust-templates cli` (or `egui-app`, `plugin`, `lib`).

### From RustRover

1. File → New → Project (or **New Project** on the Welcome screen), choose **Rust**.
2. Next to the template list, click **+** (Add Custom Template), enter the URL
   `https://github.com/tiefkuehllachs/rust-templates` and a name such as `rust-templates`.
   RustRover offers to install cargo-generate if it is missing.
3. Pick the new template, choose a folder and create the project. cargo-generate asks which
   template (`cli`, `egui-app`, `plugin`, `lib`), the description and the template's options.

If the wizard does not let you choose one of the templates, use RustRover's terminal instead and
open the new folder as a project:

```
cargo generate tiefkuehllachs/rust-templates egui-app --name my-app
```

## Working on the templates

`python tools/do.py check` generates every template with every option into a temp folder and runs
build, test, clippy and fmt on each.

## License

MIT for this repository. Projects generated from it carry no license until you add one.
