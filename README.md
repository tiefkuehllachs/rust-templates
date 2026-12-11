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

RustRover's wizard runs cargo-generate without a terminal, so nothing can be asked: no choice of
template, no options. Each template is therefore also mirrored into its own repository with the
template at its root:

| Template | URL for RustRover |
|---|---|
| `cli` | `https://github.com/tiefkuehllachs/rust-template-cli` |
| `egui-app` | `https://github.com/tiefkuehllachs/rust-template-egui-app` |
| `plugin` | `https://github.com/tiefkuehllachs/rust-template-plugin` |
| `lib` | `https://github.com/tiefkuehllachs/rust-template-lib` |

1. File → New → Project (or **New Project** on the Welcome screen), choose **Rust**.
2. Next to the template list, click **+** (Add Custom Template), enter one of the URLs above and a
   name such as `egui-app`. Repeat for the others you want.
3. Pick the template, choose a folder and create the project. The defaults apply: a generic
   description (change it in `Cargo.toml` and the README), subcommands on for `cli`, the settings
   file on for `egui-app`.

For the options, use the terminal: `cargo generate tiefkuehllachs/rust-templates egui-app`.
The mirrors are updated from this repository; change templates here, not there.

## Working on the templates

`python tools/do.py check` generates every template with every option into a temp folder (without
prompts, like an IDE) and runs build, test, clippy and fmt on each. `python tools/do.py publish`
pushes this repository and updates the four mirrors.

## License

MIT for this repository. Projects generated from it carry no license until you add one.
