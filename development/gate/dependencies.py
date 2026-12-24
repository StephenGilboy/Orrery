"""Refuses a dependency without an exact version, and one that the Core may not have (D-64).

    python3 -I development/gate/dependencies.py

Cargo itself says what the workspace and each spike use, so a renamed, optional or patched
dependency is seen as what it is. Path dependencies have no version; settings.py judges them.
Exit 0 clean, 1 with one finding a line.
"""
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

EXACT = re.compile(r"=\s*\d+\.\d+\.\d+(?:-[\w.-]+)?(?:\+[\w.-]+)?")
FULL_COMMIT = re.compile(r"[?&]rev=[0-9a-f]{40}(?:[&#]|$)")
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
# By the kind of dependency, as Cargo names it: None is a normal one.
CORE_MAY_USE = {None: {"serde", "thiserror"}, "dev": {"serde", "thiserror", "serde_json", "proptest"}}


def version_findings(metadata):
    """Loose versions that our own packages ask for, and packages from git without a full commit id."""
    found = []
    for package in metadata["packages"]:
        source = package["source"]
        if source is None:
            loose = [d for d in package["dependencies"] if not d.get("path") and not EXACT.fullmatch(d["req"])]
            found += [f"{package['name']}: {d['name']} {d['req']} is not an exact version, like =1.2.3" for d in loose]
        elif source.startswith("git+") and not FULL_COMMIT.search(source):
            found.append(f"{package['name']}: comes from git without a full commit id as its rev")
    return found


def table_findings(manifest):
    """Loose versions in the workspace's own table, also of entries that no crate uses yet."""
    found = []
    for name, entry in manifest.get("workspace", {}).get("dependencies", {}).items():
        entry = {"version": entry} if isinstance(entry, str) else entry
        version = entry.get("version", "*")
        if "path" not in entry and not EXACT.fullmatch(version):
            found.append(f"[workspace.dependencies]: {name} {version} is not an exact version, like =1.2.3")
    return found


def core_findings(metadata):
    """What the Core uses and may not. It holds every rule, so it reaches nothing outside (D-10)."""
    core = Path(metadata["workspace_root"], "crates/core/Cargo.toml")
    found = []
    for package in metadata["packages"]:
        if Path(package.get("manifest_path", "")) != core:
            continue
        for used in package["dependencies"]:
            allowed = used["name"] in CORE_MAY_USE.get(used["kind"], ()) and used["source"] == CRATES_IO
            # [patch] swaps a package without a word in the manifest of the crate that uses it.
            sources = {p["source"] for p in metadata["packages"] if p["name"] == used["name"]}
            if not allowed or sources - {CRATES_IO}:
                kind = used["kind"] or "normal"
                found.append(f"{package['name']}: {used['name']} is no {kind} dependency the Core may have (D-64)")
    return found


def cargo_metadata(manifest):
    command = ["cargo", "metadata", "--all-features", "--locked", "--format-version", "1", "--manifest-path", manifest]
    return json.loads(subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True).stdout)


def main():
    spikes = sorted(p for p in Path("spikes").rglob("Cargo.toml") if "target" not in p.parts)
    found = []
    for manifest in [Path("Cargo.toml"), *spikes]:
        found += table_findings(tomllib.loads(manifest.read_text()))
        try:
            metadata = cargo_metadata(manifest)
        except subprocess.CalledProcessError:
            found.append(f"{manifest}: Cargo could not read it; its own words are above")
            continue
        found += version_findings(metadata) + core_findings(metadata)
    for line in dict.fromkeys(found):
        print(line)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
