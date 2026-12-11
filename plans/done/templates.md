# Templates

Four cargo-generate templates in one public repo, pickable from RustRover or `cargo generate`:
`cli`, `egui-app`, `plugin`, `lib`. They follow the house rust conventions (one crate unless there
are really several, a module per topic, errors as `Result` with a clear one-line message, clippy
clean, edition 2024, stable toolchain). Prompts: project name, a one-line `description`, plus
options (`cli`: `subcommands`, `egui-app`: `settings`). Generated projects bring only a README and
config: `.gitignore`, `rustfmt.toml`, `rust-toolchain.toml`, `[lints]` in Cargo.toml,
`authors = ["tiefkuehllachs"]`. No hooks, no plans, no CI, no helper scripts, no license file.

## Checklist

- [x] **1 - Repo skeleton.** cargo-generate installed, git repo, root README, LICENSE (MIT),
  root `cargo-generate.toml` with the sub-templates, `tools/do.py check`.
  Done when: `cargo generate --version` works and `git ls-files` is clean of local-only files.
- [x] **2 - lib template.** Library crate: `src/lib.rs` with one small documented example function
  and unit tests, one integration test in `tests/`, README from the description.
  Done when: `python tools/do.py check lib` passes.
- [x] **3 - cli template.** clap (derive) + anyhow; errors printed as one line with exit code 1.
  Option `subcommands` (bool, default true): yes = `src/commands/` with one module per command (two
  example commands) and a `Command` enum in `main.rs`; no = one command with a couple of flags.
  Tests in the same files.
  Done when: `python tools/do.py check cli` passes for both values.
- [x] **4 - egui-app template.** eframe/egui (current release) in the shape of the conventions: an
  `App` struct implementing `eframe::App`, one module per screen with `fn ui(&mut self, ui)`, a top
  panel + central panel, a logic module without egui with tests; release builds without console.
  Option `settings` (bool, default true): yes = `settings.rs` (serde + toml, window size and theme in
  the OS config folder), no = none.
  Done when: `python tools/do.py check egui-app` passes for both values. No window is ever started.
- [x] **5 - plugin template.** nih-plug pinned to a commit, a gain plugin with one parameter, VST3 +
  CLAP, an `xtask` workspace member for `cargo xtask bundle`, a minimal `nih_plug_egui` editor with
  one slider, real-time rules noted where they matter (no allocation, locking or printing in
  `process`).
  Done when: `python tools/do.py check plugin` passes including the bundle, and the `.vst3` and
  `.clap` files exist.
- [x] **6 - RustRover.** Find out how RustRover's cargo-generate project wizard handles a Git URL
  with sub-templates; write the working way into the README (sub-template prompt, or the template name as an argument
  / one URL per template if the wizard can't choose).
  Done when: the README section describes a way that works, checked with `cargo generate` from the
  local path the same way the wizard calls it.
- [x] **7 - Wrap up.** `python tools/do.py check` for everything, README final, plan to `plans/done/`.
  Done when: the full check passes.
- [x] **8 - Publish.** `gh repo create tiefkuehllachs/rust-templates --public --source . --push`,
  then generate from the GitHub URL once. Needs an explicit yes before running.
  Done when: `cargo generate tiefkuehllachs/rust-templates lib ...` works from GitHub.

## Decisions

- 2026-12-11: one repo, sub-templates; public; MIT for the repo, no license in generated projects;
  options only where they change the shape (cli subcommands, egui settings).
- 2026-12-11: same lints, rustfmt.toml and toolchain file in every template. The plugin ships its
  Cargo.lock (a fresh resolve against the pinned nih-plug pulls an ab_glyph/owned_ttf_parser pair that
  does not compile) and allows `semicolon_in_expressions_from_non_local_macros` (raised inside the
  VST3 export macro). VST3 class id derived from the project name by a generation hook.
- 2026-12-11: cargo-generate 0.26 takes the template as a positional argument (no `--subfolder`).
  The RustRover docs say custom templates are added by Git URL; whether the wizard lets you pick a
  sub-template is not documented, so the README also gives the terminal command.

## Try it

1. `cargo generate tiefkuehllachs/rust-templates` (or the RustRover way from the README).
2. Pick a template, give a name and a description, answer the option.
3. `cargo run` in the new folder (`cargo xtask bundle <name> --release` for the plugin).

## Report

Done 2026-12-11: all 8 items. Full check: 6 variants pass (build, test, clippy, fmt, plugin bundle).
Published as https://github.com/tiefkuehllachs/rust-templates (public); generating `lib` from
GitHub and testing it works. Not checked: RustRover's wizard with the URL, Linux builds of egui-app.
