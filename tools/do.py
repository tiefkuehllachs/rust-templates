"""Commands for working on the templates. Standard library only.

    python tools/do.py check [template]   generate every variant into a temp folder, then build,
                                          clippy (-D warnings) and fmt --check each one
    python tools/do.py publish [template]  push main, then mirror each template folder into its own
                                          repo rust-template-<name> (template at the root)
"""

import os
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Every template with every option combination the check generates. A new option = new lines here.
VARIANTS = [
    ("lib", {}),
    ("cli", {}),
    ("egui-app", {}),
    ("plugin", {}),
    ("workspace", {}),
]

# Extra commands for a template after the common checks (the package name keeps its hyphen).
EXTRA = {
    "plugin": [["cargo", "xtask", "bundle", "check-plugin", "--release"]],
}

EXE = ".exe" if os.name == "nt" else ""

# Files a template must have produced in the target folder after its extra commands.
OUTPUTS = {
    "plugin": ["bundled/check-plugin.vst3", "bundled/check-plugin.clap"],
    "workspace": ["debug/check-workspace" + EXE, "debug/check-workspace-cli" + EXE],
}

COMMON = [
    ["cargo", "build"],
    ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
    ["cargo", "fmt", "--check"],
]


def run(command, cwd):
    print("  $ " + " ".join(command))
    return subprocess.run(command, cwd=cwd).returncode == 0


def generate(template, options, into):
    name = "check-" + template
    # Silent and without a description, like RustRover's wizard: every placeholder needs a default.
    command = ["cargo", "generate", "--path", ROOT, template, "--name", name,
               "--destination", into, "--silent", "--vcs", "none"]
    for key, value in options.items():
        command += ["--define", f"{key}={value}"]
    if not run(command, ROOT):
        return None
    return os.path.join(into, name)


def toml_value(value):
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, list):
        return "[" + ", ".join(toml_value(v) for v in value) + "]"
    return '"' + str(value).replace("\\", "\\\\").replace('"', '\\"') + '"'


def mirror_tree(template, into):
    """Writes the template as a mirror repo tree: placeholders become a hook that sets the defaults.

    RustRover runs cargo-generate without a terminal, where any prompt fails ("not a terminal"),
    even with --silent. A pre hook that sets every value means nothing is asked.
    """
    shutil.copytree(os.path.join(ROOT, template), into)
    path = os.path.join(into, "cargo-generate.toml")
    with open(path, "rb") as file:
        config = tomllib.load(file)
    placeholders = config.pop("placeholders", {})
    lines = [f"variable::set({toml_value(k)}, {toml_value(p['default'])});"
             for k, p in placeholders.items()]
    with open(os.path.join(into, "defaults.rhai"), "w", newline="\n") as file:
        file.write("// Sets every value, so generating asks nothing (IDE wizards have no terminal).\n")
        file.write("\n".join(lines) + "\n")
    section = config.setdefault("template", {})
    section["ignore"] = ["defaults.rhai"] + section.get("ignore", [])
    hooks = config.setdefault("hooks", {})
    hooks["pre"] = ["defaults.rhai"] + hooks.get("pre", [])
    out = []
    for name, table in [("template", section)] + [(k, v) for k, v in config.items() if k != "template"]:
        if name == "conditional":
            for condition, rule in table.items():
                out.append(f"[conditional.'{condition}']")
                out += [f"{k} = {toml_value(v)}" for k, v in rule.items()] + [""]
            continue
        out.append(f"[{name}]")
        out += [f"{k} = {toml_value(v)}" for k, v in table.items()] + [""]
    with open(path, "w", newline="\n") as file:
        file.write("\n".join(out))


def check_mirror(template, temp):
    """Generates the mirror the way RustRover does (--init --force, no terminal) and builds it."""
    tree = os.path.join(temp, "mirror-" + template)
    mirror_tree(template, tree)
    project = os.path.join(temp, "rr-" + template)
    os.makedirs(project)
    command = ["cargo", "generate", "--name", "rr-" + template, "--path", tree, "--init", "--force"]
    print("  $ " + " ".join(command))
    generated = subprocess.run(command, cwd=project, stdin=subprocess.DEVNULL,
                               capture_output=True, text=True)
    if generated.returncode != 0:
        print(generated.stdout + generated.stderr)
        return False
    return run(["cargo", "build"], project)


def check(arguments):
    wanted = arguments[0] if arguments else None
    variants = [v for v in VARIANTS if wanted in (None, v[0])]
    if not variants:
        print("unknown template: " + wanted)
        return False
    failed = []
    with tempfile.TemporaryDirectory(prefix="rust-templates-") as temp:
        # One shared target folder keeps repeated builds fast.
        os.environ["CARGO_TARGET_DIR"] = os.path.join(temp, "target")
        for number, (template, options) in enumerate(variants):
            label = template + (" " + str(options) if options else "")
            print(f"== {label}")
            into = os.path.join(temp, str(number))
            os.makedirs(into)
            project = generate(template, options, into)
            steps = COMMON + EXTRA.get(template, [])
            if project is None or not all(run(step, project) for step in steps):
                failed.append(label)
                continue
            target = os.environ["CARGO_TARGET_DIR"]
            missing = [o for o in OUTPUTS.get(template, []) if not os.path.exists(os.path.join(target, o))]
            for output in missing:
                print("  missing: " + output)
            if missing:
                failed.append(label)
        for template in dict.fromkeys(v[0] for v in variants):
            print(f"== mirror {template}")
            if not check_mirror(template, temp):
                failed.append("mirror " + template)
        os.environ.pop("CARGO_TARGET_DIR", None)
    print("failed: " + ", ".join(failed) if failed else f"all {len(variants)} variants passed")
    return not failed


OWNER = "tiefkuehllachs"
TEMPLATES = ["cli", "egui-app", "plugin", "lib", "workspace"]


def mirror_name(template):
    """Each template is also its own repo with the template at its root, for IDE wizards."""
    return "rust-template-" + template


def publish(arguments):
    """Pushes main, then each template folder (git subtree split) to its own mirror repo."""
    wanted = [t for t in TEMPLATES if not arguments or t in arguments]
    if not run(["git", "push", "origin", "main"], ROOT):
        return False
    for template in wanted:
        repo = f"{OWNER}/{mirror_name(template)}"
        print(f"== {repo}")
        exists = subprocess.run(["gh", "repo", "view", repo], cwd=ROOT,
                                capture_output=True).returncode == 0
        if not exists:
            description = f"cargo-generate template ({template}), mirrored from {OWNER}/rust-templates"
            if not run(["gh", "repo", "create", repo, "--public", "--description", description], ROOT):
                return False
        head = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT,
                              capture_output=True, text=True).stdout.strip()
        with tempfile.TemporaryDirectory(prefix="mirror-") as temp:
            tree = os.path.join(temp, template)
            mirror_tree(template, tree)
            steps = [["git", "init", "-q", "-b", "main"], ["git", "add", "-A"],
                     ["git", "commit", "-q", "-m", f"{template} template from rust-templates {head}"],
                     ["git", "push", "-q", "--force", f"https://github.com/{repo}.git", "main"]]
            if not all(run(step, tree) for step in steps):
                return False
    return True


COMMANDS = {"check": check, "publish": publish}


def main():
    if len(sys.argv) < 2 or sys.argv[1] not in COMMANDS:
        print(__doc__)
        return 2
    return 0 if COMMANDS[sys.argv[1]](sys.argv[2:]) else 1


if __name__ == "__main__":
    if shutil.which("cargo") is None:
        os.environ["PATH"] = os.path.join(os.path.expanduser("~"), ".cargo", "bin") + os.pathsep + os.environ["PATH"]
    sys.exit(main())
