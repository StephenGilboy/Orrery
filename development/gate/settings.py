"""Refuses files and settings that would let code past the gate without a word.

    python3 -I development/gate/settings.py

Cargo, clippy and rustfmt take settings from files that lie beside the code, and code that is
not in the workspace is not judged. So the only settings are the ones in the root folder, and
every crate that is built from a folder is a member of the workspace under crates/ (D-59). A test
that no step would run is refused as well, be it a crate's or one in Python.
Exit 0 clean, 1 with one finding a line.
"""
import json
import subprocess
import sys
import tomllib
from pathlib import Path, PurePosixPath

# Each of these is read by a tool. None but the root's own may exist.
ROOT_ONLY = {"clippy.toml", "rust-toolchain.toml"}
NEVER = {".clippy.toml", "rustfmt.toml", ".rustfmt.toml", "rust-toolchain"}
SCRIPTS = PurePosixPath("development/scripts")
# Cargo finds the files of each folder by itself, unless a manifest says no.
FOUND = {"autobins": "src/bin/", "autotests": "tests/", "autoexamples": "examples/", "autobenches": "benches/"}


def file_findings(names):
    """The findings about the checkout's files, each a path with / between its parts."""
    found = []
    for name in names:
        if name.endswith("/"):
            continue  # Another checkout inside this one, such as a linked worktree. It is judged by its own gate.
        path = PurePosixPath(name)
        if ".cargo" in path.parts:
            found.append(f"{name}: Cargo's settings can switch lints and tests off")
        elif path.name in NEVER or (path.name in ROOT_ONLY and name != path.name):
            found.append(f"{name}: settings of a tool belong in the root folder, in the file that is there")
        elif path.parts[0] in ("target", ".worktrees"):
            found.append(f"{name}: nothing in this folder is committed, since the gate does not read it")
        elif path.match("test*.py") and path.parts[0] == "development" and not runs(path):
            found.append(f"{name}: no step runs this test; it belongs directly in a folder of {SCRIPTS}/tests/")
    return found


def runs(path):
    """Whether check.sh would find this Python test."""
    return path.parent == SCRIPTS or path.parent.parent == SCRIPTS / "tests"


def crate_findings(metadata):
    """The findings about what Cargo would build, from `cargo metadata`."""
    crates = Path(metadata["workspace_root"], "crates")
    found = []
    for package in metadata["packages"]:
        if package["source"] is not None:
            continue
        folder = Path(package["manifest_path"]).parent
        if folder.parent != crates or package["id"] not in metadata["workspace_members"]:
            found.append(f"{folder}: a crate built from a folder is a member of the workspace, under crates/")
        found += [f"{folder}: the tests of {name} are switched off" for name in untested(package)]
    return found


def untested(package):
    """The parts of a crate whose tests Cargo would leave out, or run without checking them."""
    names = []
    for target in package["targets"]:
        kinds = set(target["kind"])
        # Cargo marks examples and benches so by default, and check.sh asks for them by name.
        off = not target["test"] and not kinds & {"custom-build", "example", "bench"}
        if off or set(target.get("required-features", [])) - set(package["features"]):
            names.append(target["name"])
        if kinds & {"lib", "rlib", "proc-macro"} and not target["doctest"]:
            names.append(f"{target['name']}'s doc comments")
    manifest = tomllib.loads(Path(package["manifest_path"]).read_text())
    names += [folder for key, folder in FOUND.items() if manifest["package"].get(key) is False]
    names += [bench["name"] for bench in manifest.get("bench", []) if bench.get("bench") is False]
    parts = [manifest.get("lib", {}), *(part for kind in ("bin", "test", "example", "bench") for part in manifest.get(kind, []))]
    return names + [part.get("name", "the library") for part in parts if part.get("harness") is False]


def output(*command):
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True).stdout


def main():
    names = output("git", "ls-files", "-z", "--cached", "--others", "--exclude-standard").split("\0")
    # Cargo is asked only once the files are clean, since it would read those settings too.
    found = file_findings(filter(None, names))
    if not found:
        found = crate_findings(json.loads(output("cargo", "metadata", "--all-features", "--locked", "--format-version", "1")))
    print("\n".join(found), end="\n" if found else "")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
