"""Commands for working on the templates. Standard library only.

    python tools/do.py check [template]   generate every variant into a temp folder, then build,
                                          test, clippy (-D warnings) and fmt --check each one
"""

import os
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Every template with every option combination the check generates. A new option = new lines here.
VARIANTS = [
    ("lib", {}),
    ("cli", {"subcommands": "true"}),
    ("cli", {"subcommands": "false"}),
    ("egui-app", {"settings": "true"}),
    ("egui-app", {"settings": "false"}),
    ("plugin", {}),
]

# Extra commands for a template after the common checks (the package name keeps its hyphen).
EXTRA = {
    "plugin": [["cargo", "xtask", "bundle", "check-plugin", "--release"]],
}

# Files a template must have produced in the target folder after its extra commands.
OUTPUTS = {
    "plugin": ["bundled/check-plugin.vst3", "bundled/check-plugin.clap"],
}

COMMON = [
    ["cargo", "build"],
    ["cargo", "test"],
    ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
    ["cargo", "fmt", "--check"],
]


def run(command, cwd):
    print("  $ " + " ".join(command))
    return subprocess.run(command, cwd=cwd).returncode == 0


def generate(template, options, into):
    name = "check-" + template
    command = ["cargo", "generate", "--path", ROOT, template, "--name", name,
               "--destination", into, "--silent", "--vcs", "none",
               "--define", "description=A check build of the " + template + " template."]
    for key, value in options.items():
        command += ["--define", f"{key}={value}"]
    if not run(command, ROOT):
        return None
    return os.path.join(into, name)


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
        os.environ.pop("CARGO_TARGET_DIR", None)
    print("failed: " + ", ".join(failed) if failed else f"all {len(variants)} variants passed")
    return not failed


COMMANDS = {"check": check}


def main():
    if len(sys.argv) < 2 or sys.argv[1] not in COMMANDS:
        print(__doc__)
        return 2
    return 0 if COMMANDS[sys.argv[1]](sys.argv[2:]) else 1


if __name__ == "__main__":
    if shutil.which("cargo") is None:
        os.environ["PATH"] = os.path.join(os.path.expanduser("~"), ".cargo", "bin") + os.pathsep + os.environ["PATH"]
    sys.exit(main())
