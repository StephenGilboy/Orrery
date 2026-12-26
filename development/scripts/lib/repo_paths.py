"""Which paths of this repository are Stephen's, and which a story's `paths:` cover (D-39, D-63, D-69, D-107).

A path has / between its parts and starts at the root of the repository.
"""
import re

# A folder ends in /. The lint tables of Cargo.toml count too (D-63), but no path tells them
# from a new dependency.
OWNER_PATHS = (
    "requirements/", ".github/", "check.sh", "development/scripts/",
    "development/gate/", "clippy.toml", "rust-toolchain.toml",
)
FORM = "an entry is a file or a folder, folder/**"


def is_owner_path(path):
    """Whether only Stephen merges a change to this path. On macOS, Check.sh is check.sh."""
    path = path.casefold()
    return any(f"{path}/".startswith(owner) if owner.endswith("/") else path == owner for owner in OWNER_PATHS)


def name_problem(path):
    """Why no path of ours looks like this, or None."""
    if set(path) & set("*?[]{}\\") or not path.isprintable():
        return "a glob character, a backslash or a character that can't be printed in its name"
    if set(path.split("/")) & {"", ".", ".."}:
        return "an empty, . or .. part in its path"
    return None


def is_entry(entry):
    """Whether this can stand in a story's `paths:`."""
    return name_problem(re.sub(r"/(\*\*)?\Z", "", entry)) is None


def covers(entry, path):
    """Whether an entry of `paths:` takes in this path. Upper and lower case count."""
    folder = entry.removesuffix("**")
    return path.startswith(folder) if folder.endswith("/") else path == folder
