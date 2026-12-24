"""What a workflow of this repository may hold. Anything not named here is a finding."""
import re

import yaml

CHECKOUT = re.compile(r"actions/checkout@[0-9a-f]{40}")
READ_ONLY = {"contents": "read"}
# PyYAML reads the key `on` as True.
WORKFLOW_KEYS = {"name", True, "permissions", "jobs"}
JOB_KEYS = {"name", "runs-on", "timeout-minutes", "permissions", "steps"}


def findings(text):
    """Every way in which one workflow file does more than call check.sh."""
    flow = yaml.safe_load(text)
    found = [f"key {key!r}" for key in flow if key not in WORKFLOW_KEYS]
    on = flow.get(True)
    triggers = on if isinstance(on, dict) else dict.fromkeys([on] if isinstance(on, str) else on or [])
    found += [f"trigger {name}" for name in triggers if name not in ("pull_request", "push")]
    if "pull_request" not in triggers or triggers["pull_request"] is not None:
        found.append("it does not run on every pull request")
    if flow.get("permissions") != READ_ONLY:
        found.append(f"permissions {flow.get('permissions')}")
    for name, job in flow.get("jobs", {}).items():
        found += [f"{name}: {problem}" for problem in job_findings(job)]
    return found


def job_findings(job):
    found = [f"key {key!r}" for key in job if key not in JOB_KEYS]
    if job.get("permissions", READ_ONLY) != READ_ONLY:
        found.append(f"permissions {job['permissions']}")
    if job.get("runs-on") != "ubuntu-24.04":
        found.append(f"runner {job.get('runs-on')}")
    steps = job.get("steps", [])
    found += [f"step {step}" for step in steps if not (calls_check(step) or checks_out(step))]
    if not any(calls_check(step) for step in steps):
        found.append("it never calls check.sh")
    return found


def calls_check(step):
    return set(step) <= {"name", "run"} and step.get("run") == "./check.sh"


def checks_out(step):
    options = step.get("with", {})
    return (
        set(step) <= {"name", "uses", "with"}
        and CHECKOUT.fullmatch(step.get("uses", "")) is not None
        and set(options) <= {"persist-credentials", "fetch-depth"}
        and options.get("persist-credentials") is False
    )


def folder_findings(folder):
    """The findings of every workflow in a folder, each with its file's name."""
    files = sorted(p for p in folder.iterdir() if p.suffix in (".yml", ".yaml"))
    return [f"{path.name}: {problem}" for path in files for problem in findings(path.read_text())]
