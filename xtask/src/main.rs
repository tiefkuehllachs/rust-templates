//! Commands for working on the templates.
//!
//!     cargo xtask check [template]     generate every template into a temp folder, then build,
//!                                      clippy (-D warnings) and fmt --check each one, then
//!                                      generate each mirror the way RustRover does and build it
//!     cargo xtask publish [template]   push main, then mirror each template folder into its own
//!                                      repo rust-template-<name> (template at the root)

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::{env, fs};

const OWNER: &str = "tiefkuehllachs";

/// Every template. A new template = a folder, one line here and one in the root
/// `cargo-generate.toml`.
const TEMPLATES: &[&str] = &["lib", "cli", "egui-app", "plugin", "workspace"];

/// Run in every generated project.
const COMMON: &[&[&str]] = &[
    &["cargo", "build"],
    &["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
    &["cargo", "fmt", "--check"],
];

/// Extra commands for a template after the common ones (the package name keeps its hyphen).
fn extra(template: &str) -> &'static [&'static [&'static str]] {
    match template {
        "plugin" => &[&["cargo", "xtask", "bundle", "check-plugin", "--release"]],
        _ => &[],
    }
}

/// Files a template must have produced in the target folder.
fn outputs(template: &str) -> Vec<String> {
    let exe = env::consts::EXE_SUFFIX;
    match template {
        "plugin" => vec![
            "bundled/check-plugin.vst3".into(),
            "bundled/check-plugin.clap".into(),
        ],
        "workspace" => vec![
            format!("debug/check-workspace{exe}"),
            format!("debug/check-workspace-cli{exe}"),
        ],
        _ => vec![],
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let (command, rest) = arguments
        .split_first()
        .map_or(("", &[][..]), |(c, r)| (c.as_str(), r));
    let wanted: Vec<&str> = TEMPLATES
        .iter()
        .copied()
        .filter(|t| rest.is_empty() || rest.iter().any(|r| r == t))
        .collect();
    let ok = match command {
        "check" if !wanted.is_empty() => check(&wanted),
        "publish" if !wanted.is_empty() => publish(&wanted),
        _ => {
            println!("usage: cargo xtask check|publish [template...]");
            println!("templates: {}", TEMPLATES.join(", "));
            return ExitCode::from(2);
        }
    };
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The repository root (the parent of `xtask/`).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn run(command: &[&str], cwd: &Path) -> bool {
    println!("  $ {}", command.join(" "));
    Command::new(command[0])
        .args(&command[1..])
        .current_dir(cwd)
        .status()
        .is_ok_and(|status| status.success())
}

/// Like `run`, with the shared target folder of a check.
fn run_in(command: &[&str], cwd: &Path, target: &Path) -> bool {
    println!("  $ {}", command.join(" "));
    Command::new(command[0])
        .args(&command[1..])
        .current_dir(cwd)
        .env("CARGO_TARGET_DIR", target)
        .status()
        .is_ok_and(|status| status.success())
}

/// A fresh, empty temp folder for one run.
fn temp_folder(name: &str) -> PathBuf {
    let folder = env::temp_dir().join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("cannot create the temp folder");
    folder
}

fn check(templates: &[&str]) -> bool {
    let temp = temp_folder("rust-templates");
    // One shared target folder keeps repeated builds fast.
    let target = temp.join("target");
    let mut failed = Vec::new();
    for template in templates {
        println!("== {template}");
        if !check_template(template, &temp, &target) {
            failed.push((*template).to_owned());
        }
    }
    for template in templates {
        println!("== mirror {template}");
        if !check_mirror(template, &temp, &target) {
            failed.push(format!("mirror {template}"));
        }
    }
    let _ = fs::remove_dir_all(&temp);
    if failed.is_empty() {
        println!("all {} templates and mirrors passed", templates.len());
    } else {
        println!("failed: {}", failed.join(", "));
    }
    failed.is_empty()
}

/// Generates the template without prompts (every placeholder needs a default) and checks it.
fn check_template(template: &str, temp: &Path, target: &Path) -> bool {
    let name = format!("check-{template}");
    let into = temp.join(template);
    fs::create_dir_all(&into).expect("cannot create a project folder");
    let root = root();
    let generate = [
        "cargo",
        "generate",
        "--path",
        root.to_str().unwrap(),
        template,
        "--name",
        &name,
        "--destination",
        into.to_str().unwrap(),
        "--silent",
        "--vcs",
        "none",
    ];
    if !run(&generate, &root) {
        return false;
    }
    let project = into.join(&name);
    let steps = COMMON.iter().chain(extra(template));
    if !steps.into_iter().all(|step| run_in(step, &project, target)) {
        return false;
    }
    let missing: Vec<String> = outputs(template)
        .into_iter()
        .filter(|o| !target.join(o).exists())
        .collect();
    for output in &missing {
        println!("  missing: {output}");
    }
    missing.is_empty()
}

/// Generates the mirror the way RustRover does (`--init --force`, no terminal) and builds it.
fn check_mirror(template: &str, temp: &Path, target: &Path) -> bool {
    let tree = temp.join(format!("mirror-{template}"));
    mirror_tree(template, &tree);
    let name = format!("rr-{template}");
    let project = temp.join(&name);
    fs::create_dir_all(&project).expect("cannot create a project folder");
    let generate = [
        "cargo",
        "generate",
        "--name",
        &name,
        "--path",
        tree.to_str().unwrap(),
        "--init",
        "--force",
    ];
    println!("  $ {}", generate.join(" "));
    let output = Command::new("cargo")
        .args(&generate[1..])
        .current_dir(&project)
        .stdin(Stdio::null())
        .output();
    match output {
        Ok(output) if output.status.success() => run_in(&["cargo", "build"], &project, target),
        Ok(output) => {
            print!("{}", String::from_utf8_lossy(&output.stdout));
            print!("{}", String::from_utf8_lossy(&output.stderr));
            false
        }
        Err(error) => {
            println!("  cannot run cargo generate: {error}");
            false
        }
    }
}

/// Writes the template as a mirror repo tree: the placeholders become a hook that sets their
/// defaults. RustRover runs cargo-generate without a terminal, where any prompt fails ("not a
/// terminal"), even with --silent; with every value set, nothing is asked.
fn mirror_tree(template: &str, into: &Path) {
    copy_folder(&root().join(template), into);
    let path = into.join("cargo-generate.toml");
    let text = fs::read_to_string(&path).expect("cannot read cargo-generate.toml");
    let mut config: toml::Table = text.parse().expect("cargo-generate.toml is not valid TOML");

    let mut script = String::from(
        "// Sets every value, so generating asks nothing (IDE wizards have no terminal).\n",
    );
    if let Some(toml::Value::Table(placeholders)) = config.remove("placeholders") {
        for (name, placeholder) in &placeholders {
            let default = placeholder
                .get("default")
                .unwrap_or_else(|| panic!("placeholder `{name}` in {template} has no default"));
            script.push_str(&format!("variable::set(\"{name}\", {default});\n"));
        }
    }
    fs::write(into.join("defaults.rhai"), script).expect("cannot write defaults.rhai");

    prepend(&mut config, "template", "ignore", "defaults.rhai");
    prepend(&mut config, "hooks", "pre", "defaults.rhai");
    fs::write(&path, toml::to_string(&config).expect("cannot write TOML"))
        .expect("cannot write cargo-generate.toml");
}

/// Puts `value` first in the list `table.key`, creating both if needed.
fn prepend(config: &mut toml::Table, table: &str, key: &str, value: &str) {
    let table = config
        .entry(table)
        .or_insert_with(|| toml::Value::Table(toml::Table::new()))
        .as_table_mut()
        .expect("not a table");
    let list = table
        .entry(key)
        .or_insert_with(|| toml::Value::Array(Vec::new()))
        .as_array_mut()
        .expect("not a list");
    list.insert(0, toml::Value::String(value.to_owned()));
}

fn copy_folder(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("cannot create a folder");
    for entry in fs::read_dir(from).expect("cannot read a template folder") {
        let entry = entry.expect("cannot read a folder entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("cannot read a file type").is_dir() {
            copy_folder(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("cannot copy a file");
        }
    }
}

fn mirror_name(template: &str) -> String {
    format!("rust-template-{template}")
}

/// Pushes main, then each template as a fresh commit to its own mirror repo.
fn publish(templates: &[&str]) -> bool {
    let root = root();
    if !run(&["git", "push", "origin", "main"], &root) {
        return false;
    }
    let head = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .current_dir(&root)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default();
    for template in templates {
        let repo = format!("{OWNER}/{}", mirror_name(template));
        println!("== {repo}");
        let exists = Command::new("gh")
            .args(["repo", "view", &repo])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if !exists {
            let description = format!(
                "cargo-generate template ({template}), mirrored from {OWNER}/rust-templates"
            );
            if !run(
                &[
                    "gh",
                    "repo",
                    "create",
                    &repo,
                    "--public",
                    "--description",
                    &description,
                ],
                &root,
            ) {
                return false;
            }
        }
        let temp = temp_folder("rust-template-mirror");
        let tree = temp.join(template);
        mirror_tree(template, &tree);
        let message = format!("{template} template from rust-templates {head}");
        let url = format!("https://github.com/{repo}.git");
        let steps: [&[&str]; 4] = [
            &["git", "init", "-q", "-b", "main"],
            &["git", "add", "-A"],
            &["git", "commit", "-q", "-m", &message],
            &["git", "push", "-q", "--force", &url, "main"],
        ];
        let pushed = steps.iter().all(|step| run(step, &tree));
        let _ = fs::remove_dir_all(&temp);
        if !pushed {
            return false;
        }
    }
    true
}
