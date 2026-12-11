# Lean templates and a workspace template

The templates drop their example tests and options; a new `workspace` template joins them.

## Items

- [x] **1 - lib and plugin without tests.** No test modules, no `tests/`, no doctests.
  Done when: `cargo xtask check lib` and `check plugin` pass; a grep for test attributes
  finds nothing.
- [x] **2 - cli lean.** One `main.rs` with one command, no `subcommands` option.
  Done when: `check cli` passes; no `src/commands`.
- [x] **3 - egui-app lean.** No settings option, no task list: top bar, one counter screen.
  Done when: `check egui-app` passes; no `settings`, `dirs`, `serde` or `tasks` in the folder.
- [x] **4 - workspace template.** `crates/core` (logic), `crates/app` (egui, binary `<name>`),
  `crates/cli` (clap, binary `<name>-cli`); versions, dependencies and lints in the workspace.
  Done when: `check workspace` passes and both binaries exist.
- [x] **5 - check, README, root config.** `cargo test` leaves the check; `workspace` joins
  `sub_templates`, the mirror list and the README.
  Done when: full `check` passes for all 5 templates and all 5 mirrors.
- [x] **6 - Check in Rust.** `tools/do.py` becomes `xtask/` (`cargo xtask check|publish`); the repo has no
  Python.
  Done when: `cargo xtask check` passes for all 5 templates and mirrors; `git ls-files` lists no `.py`.
- [ ] **7 - Publish.** `cargo xtask publish` (creates `rust-template-workspace`).
  Done when: generating each mirror from GitHub without a terminal gives the full project.

## Decisions

- 2026-12-11: one variant per template; the old options (cli subcommands, egui settings file)
  remain only in the git history.
- 2026-12-11: workspace packages carry the project name (`<name>-core`, `<name>-app`,
  `<name>-cli`) so they stay unique.
- 2026-12-11: the repo is pure Rust; the check is an xtask with its own workspace, so it never
  mixes with the templates.

## Try it

Add `https://github.com/tiefkuehllachs/rust-template-workspace` as a custom template in RustRover,
create a project, then `cargo run -p <name>-app` and `cargo run -p <name>-cli -- World`.
