"""Exact versions, and what the Core may use. The registry is out of reach here, so Cargo's answers are written by hand."""
import importlib.util
import unittest

from support import LOCK, ROOT, SPIKE, WorkspaceCase, run

spec = importlib.util.spec_from_file_location("dependencies", ROOT / "development/gate/dependencies.py")
dependencies = importlib.util.module_from_spec(spec)

CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
COMMIT = "0123456789abcdef0123456789abcdef01234567"


def dependency(name, req="=1.2.3", kind=None, source=CRATES_IO, **more):
    return {"name": name, "req": req, "kind": kind, "source": source, **more}


def metadata(*uses, crate="git", resolved=()):
    """Cargo's answer for a workspace with one crate."""
    package = {"name": crate, "source": None, "manifest_path": f"/w/crates/{crate}/Cargo.toml", "dependencies": list(uses)}
    others = [{"name": name, "source": source} for name, source in resolved]
    return {"workspace_root": "/w", "packages": [package, *others]}


class Rules(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        spec.loader.exec_module(dependencies)

    def assert_named(self, found, name):
        self.assertEqual(len(found), 1, found)
        self.assertIn(name, found[0])

    def test_given_an_exact_version_when_read_then_it_passes(self):
        for req in ("=1.2.3", "=0.0.1-rc.1", "=1.2.3+build.5"):
            with self.subTest(req):
                self.assertEqual(dependencies.version_findings(metadata(dependency("thing", req))), [])

    def test_given_a_loose_version_when_read_then_the_dependency_is_named(self):
        for req in ("^1.2.3", "=1.2", "=1", "*", ">=1.2.3", "~1.2.3", "=1.2.*", "=1.2.3, <2"):
            for kind in (None, "dev", "build"):
                with self.subTest((req, kind)):
                    self.assert_named(dependencies.version_findings(metadata(dependency("thing", req, kind))), "thing")

    def test_given_a_crate_of_the_workspace_when_read_then_it_needs_no_version(self):
        used = dependency("core-rules", "*", source=None, path="/w/crates/core")
        self.assertEqual(dependencies.version_findings(metadata(used)), [])

    def test_given_the_workspaces_own_table_when_an_unused_entry_is_loose_then_it_is_named(self):
        for entry in ("1.2.3", {"version": "1.2.3", "features": []}, {"git": "https://a.example/thing"}):
            with self.subTest(entry):
                self.assert_named(dependencies.table_findings({"workspace": {"dependencies": {"thing": entry}}}), "thing")
        fine = {"a": "=1.2.3", "b": {"version": "=1.2.3"}, "c": {"path": "crates/c"}}
        self.assertEqual(dependencies.table_findings({"workspace": {"dependencies": fine}}), [])

    def test_given_a_package_from_git_when_it_names_no_full_commit_then_it_is_named(self):
        for query, wanted in (("", 1), ("?branch=main", 1), ("?rev=0123456", 1), (f"?rev={COMMIT}", 0)):
            with self.subTest(query):
                answer = metadata(resolved=[("thing", f"git+https://a.example/thing{query}#{COMMIT}")])
                found = dependencies.version_findings(answer)
                self.assertEqual(len(found), wanted, found)
                self.assertTrue(all("thing" in line for line in found))

    def test_given_the_core_when_it_uses_what_it_may_then_it_passes(self):
        uses = [dependency("serde"), dependency("thiserror")]
        uses += [dependency(name, kind="dev") for name in ("serde", "thiserror", "serde_json", "proptest")]
        answer = metadata(*uses, crate="core", resolved=[("serde", CRATES_IO), ("syn", CRATES_IO)])
        self.assertEqual(dependencies.core_findings(answer), [])

    def test_given_the_core_when_it_uses_anything_else_then_it_is_named(self):
        for used in (
            dependency("serde_json"),
            dependency("proptest"),
            dependency("tokio"),
            dependency("insta", kind="dev"),
            dependency("serde", kind="build"),
            dependency("git", kind="dev", source=None, path="/w/crates/git"),
            dependency("serde", source=f"git+https://a.example/serde?rev={COMMIT}"),
            dependency("tokio", target="cfg(windows)", optional=True, rename="serde"),
        ):
            with self.subTest(used):
                self.assert_named(dependencies.core_findings(metadata(used, crate="core")), used["name"])
                self.assertEqual(dependencies.core_findings(metadata(used)), [])

    def test_given_the_core_in_another_folder_or_under_another_name_when_read_then_it_is_still_the_core(self):
        moved = metadata(dependency("tokio"), crate="rules")
        moved["packages"][0]["name"] = "core-rules"
        self.assert_named(dependencies.core_findings(moved), "tokio")

    def test_given_a_patch_that_swaps_what_the_core_uses_when_read_then_it_is_named(self):
        swapped = [("serde", f"git+https://a.example/serde?rev={COMMIT}#{COMMIT}")]
        found = dependencies.core_findings(metadata(dependency("serde"), crate="core", resolved=swapped))
        self.assert_named(found, "serde")


class Step(WorkspaceCase):
    """The same through check.sh, with Cargo's real answers about packages from a local git repository."""

    def pinned(self, version="=0.0.0"):
        self.stand_in("thing", "")
        _, commit = run(["git", "rev-parse", "HEAD"], self.outside / "thing")
        return f'{{ git = "file://{self.outside}/thing", rev = "{commit.strip()}", version = "{version}" }}\n'

    def test_given_an_exact_dependency_when_checked_then_it_passes(self):
        self.manifest(f"thing = {self.pinned()}")
        self.assert_passes("dependencies")

    def test_given_a_loose_dependency_in_each_kind_of_table_when_checked_then_it_is_named(self):
        loose = self.pinned("0.0.0")
        for header in ("", "[dev-dependencies]\n", "[build-dependencies]\n", "[target.'cfg(windows)'.dependencies]\n"):
            with self.subTest(header):
                self.manifest(f"{header}thing = {loose}")
                self.assert_refused("dependencies", "sample: thing ")
        self.manifest(f"other = {loose.replace(' }', ', package = "thing", optional = true }')}")
        self.assert_refused("dependencies", "sample: thing ")

    def test_given_a_dependency_from_a_moving_branch_when_checked_then_it_is_named(self):
        self.stand_in("thing", "")
        self.manifest(f'thing = {{ git = "file://{self.outside}/thing", version = "=0.0.0" }}\n')
        self.assert_refused("dependencies", "thing: ")
        self.manifest(f'thing = {{ git = "file://{self.outside}/thing", version = "=0.0.0", optional = true }}\n')
        self.assert_refused("dependencies", "thing: ")

    def test_given_a_loose_entry_in_the_workspaces_table_when_checked_then_it_is_named(self):
        settings = (self.root / "Cargo.toml").read_text()
        self.write("Cargo.toml", settings.replace("[workspace.dependencies]\n", '[workspace.dependencies]\nthing = "1.2.3"\n'))
        self.assert_refused("dependencies", "thing ")

    def test_given_the_core_when_it_reaches_outside_then_it_is_named(self):
        self.write("crates/core/Cargo.toml", (self.root / "crates/sample/Cargo.toml").read_text().replace('"sample"', '"core-rules"'))
        self.write("crates/core/src/lib.rs", "//! The Core.\n")
        self.assert_passes("dependencies")
        manifest = (self.root / "crates/core/Cargo.toml").read_text()
        self.write("crates/core/Cargo.toml", f"{manifest}thing = {self.pinned()}")
        self.manifest()
        self.assert_refused("dependencies", "core-rules: thing ")

    def test_given_a_spike_with_a_loose_dependency_when_checked_then_it_is_named(self):
        self.write("spikes/ui/src/lib.rs", "")
        self.write("spikes/ui/Cargo.toml", '[package]\nname = "ui"\nversion = "0.0.0"\nedition = "2024"\n\n[workspace]\n\n[dependencies]\n' f"thing = {self.pinned('0.0.0')}")
        self.manifest()
        code, out = run(["cargo", "generate-lockfile", "--quiet"], self.root / "spikes/ui")
        self.assertEqual(code, 0, out)
        self.assert_refused("dependencies", "ui: thing ")
        (self.root / "spikes/ui/Cargo.lock").unlink()
        self.assert_refused("dependencies", "spikes/ui/Cargo.toml: ")

    def test_given_a_loose_entry_in_a_spikes_own_table_when_checked_then_it_is_named(self):
        self.write("spikes/ui/src/lib.rs", "")
        self.write("spikes/ui/Cargo.toml", f'{SPIKE}\n[workspace.dependencies]\nthing = "1.2.3"\n')
        self.write("spikes/ui/Cargo.lock", LOCK)
        self.assert_refused("dependencies", "thing 1.2.3 is not an exact version")


if __name__ == "__main__":
    unittest.main()
