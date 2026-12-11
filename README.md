# rust-templates

[cargo-generate](https://github.com/cargo-generate/cargo-generate) templates for new Rust projects:

| Template | What you get |
|---|---|
| `cli` | command line tool with clap and anyhow, one `main.rs` |
| `egui-app` | desktop app with eframe/egui: top bar, one screen module |
| `plugin` | VST3/CLAP audio plugin with nih-plug and a small egui editor |
| `lib` | library crate with doc comments |
| `workspace` | Cargo workspace: egui app and command line tool on one core crate |

Every project starts with a README, `rustfmt.toml`, `rust-toolchain.toml` (stable) and a set of
clippy lints in `Cargo.toml`. The templates are lean: no example tests, no options.

## Use

```
cargo install cargo-generate
cargo generate tiefkuehllachs/rust-templates
```

It asks which template, the project name, and a one-line description.
To pick a template directly: `cargo generate tiefkuehllachs/rust-templates cli` (or `egui-app`, `plugin`, `lib`, `workspace`).

### From RustRover

RustRover's wizard runs cargo-generate without a terminal, so nothing can be asked, not even
which template. Each template is therefore also mirrored into its own repository with the
template at its root:

| Template | URL for RustRover |
|---|---|
| `cli` | `https://github.com/tiefkuehllachs/rust-template-cli` |
| `egui-app` | `https://github.com/tiefkuehllachs/rust-template-egui-app` |
| `plugin` | `https://github.com/tiefkuehllachs/rust-template-plugin` |
| `lib` | `https://github.com/tiefkuehllachs/rust-template-lib` |
| `workspace` | `https://github.com/tiefkuehllachs/rust-template-workspace` |

1. File → New → Project (or **New Project** on the Welcome screen), choose **Rust**.
2. Next to the template list, click **+** (Add Custom Template), enter one of the URLs above and a
   name such as `egui-app`. Repeat for the others you want.
3. Pick the template, choose a folder and create the project. The description is a generic
   default; change it in `Cargo.toml` and the README.

The mirrors are updated from this repository; change templates here, not there.

## Working on the templates

`python tools/do.py check` generates every template into a temp folder and runs build, clippy and
fmt on each, then generates each mirror the way RustRover does and builds it. `python tools/do.py publish`
pushes this repository and updates the mirrors.

## License

MIT for this repository. Projects generated from it carry no license until you add one.
