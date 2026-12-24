"""What Cargo says about the workspace and about each spike. settings.py and dependencies.py ask it."""
import json
import subprocess
from pathlib import Path


def spikes():
    return sorted(path for path in Path("spikes").rglob("Cargo.toml") if "target" not in path.parts)


def metadata(manifest):
    """Cargo's answer, or None when it can't read the manifest; its own words are then on the error output."""
    command = ["cargo", "metadata", "--all-features", "--locked", "--format-version", "1", "--manifest-path", manifest]
    done = subprocess.run(command, stdout=subprocess.PIPE, text=True)
    return json.loads(done.stdout) if done.returncode == 0 else None


def unread(manifest):
    return f"{manifest}: Cargo could not read it; its own words are above"
