"""What a workflow of this repository may hold. Anything not named here is a finding."""
import yaml

# v7.0.1. The whole id, because GitHub also answers with commits of forks under this name.
CHECKOUT = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"
READ_ONLY = {"contents": "read"}

# One command a step, exactly (D-105). Only this workflow may run them, and it may run nothing else.
MACOS = "macos.yml"
MACOS_COMMANDS = [
    "cargo clippy --workspace --all-targets --all-features --locked -- -D warnings",
    "cargo build --workspace --locked",
    "cargo test --workspace --all-targets --all-features --locked",
]

# What a check leaves for the next, and who may leave it (D-105). v6.1.0 of the action.
CACHE_COMMIT = "55cc8345863c7cc4c66a329aec7e433d2d1c52a9"
BUILT = "target/gate/build/debug/build"
OURS = ["app", "core-rules", "git", "index", "mcp", "service", "store"]
KEPT = "\n".join(
    [f"{BUILT}/*", *(f"!{BUILT}/{crate}" for crate in OURS)]
    + [f"target/gate/cargo/registry/{part}" for part in ("index", "cache")]
) + "\n"
KEY_FILES = "'Cargo.lock', 'Cargo.toml', 'rust-toolchain.toml', 'development/gate/Dockerfile'"
RESTORE = {
    "uses": f"actions/cache/restore@{CACHE_COMMIT}",
    "id": "kept",
    "with": {
        "lookup-only": "${{ github.event_name == 'push' }}",
        "key": "gate-${{ runner.os }}-${{ hashFiles(" + KEY_FILES + ") }}",
        "path": KEPT,
    },
}
# On a miss cache-hit is empty, not false.
SAVE = {
    "uses": f"actions/cache/save@{CACHE_COMMIT}",
    "if": "github.event_name == 'push' && steps.kept.outputs.cache-hit != 'true'",
    "with": {"key": "${{ steps.kept.outputs.cache-primary-key }}", "path": KEPT},
}

# PyYAML reads the key `on` as True.
WORKFLOW_KEYS = {"name", True, "permissions", "jobs"}
JOB_KEYS = {"name", "runs-on", "timeout-minutes", "permissions", "steps"}


def findings(name, text):
    """Every way in which the workflow in the file of this name does more than it may."""
    flow = yaml.safe_load(text)
    found = [f"key {key!r}" for key in flow if key not in WORKFLOW_KEYS]
    on = flow.get(True)
    triggers = on if isinstance(on, dict) else dict.fromkeys([on] if isinstance(on, str) else on or [])
    found += [f"trigger {name}" for name in triggers if name not in ("pull_request", "push")]
    if "pull_request" not in triggers or triggers["pull_request"] is not None:
        found.append("it does not run on every pull request")
    if triggers.get("push") != {"branches": ["main"]}:
        found.append("it does not run on every push to main")
    if flow.get("permissions") != READ_ONLY:
        found.append(f"permissions {flow.get('permissions')}")
    judge = macos_findings if name == MACOS else check_findings
    for title, job in flow.get("jobs", {}).items():
        found += [f"{title}: {problem}" for problem in job_findings(job) + judge(job)]
    return found


def job_findings(job):
    found = [f"key {key!r}" for key in job if key not in JOB_KEYS]
    if job.get("permissions", READ_ONLY) != READ_ONLY:
        found.append(f"permissions {job['permissions']}")
    return found


def check_findings(job):
    """What is wrong with a job that calls the gate."""
    found = runner_findings(job, "ubuntu-24.04")
    steps = job.get("steps", [])
    found += [f"step {step}" for step in steps
              if not (calls_check(step) or checks_out(step) or step in (RESTORE, SAVE))]
    calls = [number for number, step in enumerate(steps) if calls_check(step)]
    if not calls:
        return [*found, "it never calls check.sh"]
    if RESTORE in steps[calls[0]:]:
        found.append("the cache is restored too late, not before check.sh")
    if SAVE in steps[:calls[-1]]:
        found.append("the cache is saved too early, not after check.sh")
    return found


def macos_findings(job):
    """What is wrong with the job on macOS. macos-26 is a standard runner, so it costs nothing (D-23)."""
    found = runner_findings(job, "macos-26")
    if "timeout-minutes" not in job:
        found.append("no timeout-minutes")
    steps = job.get("steps", [])
    commands = [{"run": command} for command in MACOS_COMMANDS]
    found += [f"step {step}" for step in steps if not (step in commands or checks_out(step))]
    return found + [f"it never runs {command['run']}" for command in commands if command not in steps]


def runner_findings(job, runner):
    return [] if job.get("runs-on") == runner else [f"runner {job.get('runs-on')}"]


def calls_check(step):
    return set(step) <= {"name", "run"} and step.get("run") == "./check.sh"


def checks_out(step):
    options = step.get("with", {})
    return (
        set(step) <= {"name", "uses", "with"}
        and step.get("uses") == CHECKOUT
        and set(options) <= {"persist-credentials", "fetch-depth"}
        and options.get("persist-credentials") is False
    )


def folder_findings(folder):
    """The findings of every workflow in a folder, each with its file's name."""
    files = sorted(p for p in folder.iterdir() if p.suffix in (".yml", ".yaml"))
    return [f"{path.name}: {problem}" for path in files for problem in findings(path.name, path.read_text())]
