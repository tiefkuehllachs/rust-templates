# {{project-name}}

{{description}}

A VST3 and CLAP audio plugin built with [nih-plug](https://github.com/robbert-vdh/nih-plug): one
smoothed gain parameter and a small egui editor with a slider.

## Build

```
cargo xtask bundle {{project-name}} --release
```

The bundles land in `target/bundled/`:

- `{{project-name}}.vst3` (a folder, copy it whole)
- `{{project-name}}.clap`

To try them in a host, copy them into the plugin folders:

| | VST3 | CLAP |
|---|---|---|
| Windows | `C:\Program Files\Common Files\VST3` | `C:\Program Files\Common Files\CLAP` |
| macOS | `~/Library/Audio/Plug-Ins/VST3` | `~/Library/Audio/Plug-Ins/CLAP` |
| Linux | `~/.vst3` | `~/.clap` |

## Develop

```
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
```

- `src/lib.rs` - the plugin: parameters, audio processing, ids
- `src/editor.rs` - the plugin window
- `xtask/` - the bundler behind `cargo xtask`

`process` runs on the audio thread: no allocation, locking or printing there. Debug builds abort if
it allocates (`assert_process_allocs`).

nih-plug is pinned to one commit in `Cargo.toml`, and `Cargo.lock` pins everything else. Move the
`rev` forward on purpose and run `cargo update` afterwards.

## Ids

- CLAP id: `io.github.tiefkuehllachs.{{project-name}}`
- VST3 class id: 16 bytes, derived from the project name when the project was created

Change them before the first release if you like, then keep them: hosts find saved instances by
these ids.
