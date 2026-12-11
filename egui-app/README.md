# {{project-name}}

{{description}}

A desktop app with [eframe/egui](https://github.com/emilk/egui) for Windows and Linux.

## Commands

```
cargo run                                   # start the app
cargo test                                  # run the tests
cargo clippy --all-targets -- -D warnings   # lints
cargo fmt                                   # format
cargo build --release                       # target/release/{{project-name}}, no console window on Windows
```

On Linux the build needs the usual windowing packages, on Debian/Ubuntu:
`sudo apt install libwayland-dev libxkbcommon-dev libgl1-mesa-dev`.

## Layout

- `src/main.rs` - window options, starts the app
- `src/app.rs` - the `App`: top bar and the current screen
- `src/home.rs` - the home screen (a small task list)
- `src/tasks.rs` - the task logic, without egui, with tests
{%- if settings %}
- `src/settings.rs` - window size and theme, saved on exit to `{{project-name}}/settings.toml` in
  the OS config folder (`%APPDATA%` on Windows, `~/.config` on Linux)
{%- endif %}

A new screen is one module with a struct and `fn ui(&mut self, ui: &mut egui::Ui)`, one field in
`App` and one call in `App::ui`.
