# {{project-name}}

{{description}}

A Cargo workspace: a desktop app with [eframe/egui](https://github.com/emilk/egui) and a command
line tool, both on one core crate.

## Commands

```
cargo run -p {{project-name}}-app               # start the app
cargo run -p {{project-name}}-cli -- World      # run the command line tool
cargo clippy --all-targets -- -D warnings       # lints, whole workspace
cargo fmt                                       # format
cargo build --release                           # target/release/{{project-name}} and {{project-name}}-cli
```

On Linux the app needs the usual windowing packages, on Debian/Ubuntu:
`sudo apt install libwayland-dev libxkbcommon-dev libgl1-mesa-dev`.

## Layout

- `Cargo.toml` - the workspace: shared version, dependencies and lints
- `crates/core` - the logic, without UI; both front ends use it
- `crates/app` - the egui app (`app.rs` top bar and screen, `home.rs` the home screen)
- `crates/cli` - the command line tool (clap)

A new crate is a folder in `crates/` with its own `Cargo.toml`; `members = ["crates/*"]` picks it up.
A new screen in the app is one module with a struct and `fn ui(&mut self, ui: &mut egui::Ui)`, one
field in `App` and one call in `App::ui`.
