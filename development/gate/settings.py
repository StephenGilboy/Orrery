"""Refuses files and settings that would let code past the gate without a word.

    python3 -I development/gate/settings.py

Cargo, clippy and rustfmt take settings from files that lie beside the code, and code that is
not in the workspace is not judged. So the only settings are the ones in the root folder, and
every crate that is built from a folder is a member of the workspace under crates/ (D-59).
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
    return found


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
    # Cargo leaves these out unless asked, and they rarely hold a test.
    other = {"custom-build", "example", "bench"}
    names = [t["name"] for t in package["targets"] if not other & set(t["kind"]) and not t["test"]]
    manifest = tomllib.loads(Path(package["manifest_path"]).read_text())
    if manifest["package"].get("autotests") is False:
        names.append("tests/")
    parts = [manifest.get("lib", {}), *manifest.get("bin", []), *manifest.get("test", [])]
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
