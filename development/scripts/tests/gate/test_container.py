"""How check.sh starts its container. A fake docker writes down how it was called."""
import json
import os
import shutil
import tempfile
import unittest
from pathlib import Path

from support import ROOT, run

PROXY = "http://someone:hidden@proxy.example:3128"
PROXY_NAMES = ("HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy", "NO_PROXY", "no_proxy")
FAKE = """#!/usr/bin/env python3
import json, os, sys
args = sys.argv[1:]
with open(os.environ["FAKE_LOG"], "a") as log:
    log.write(json.dumps(args) + "\\n")
if args[0] == "build" and not os.environ.get("FAKE_BUILD"):
    open(args[args.index("--iidfile") + 1], "w").write("sha256:made-now")
sys.exit(int(os.environ.get("FAKE_" + args[0].upper(), "0")))
"""


class ContainerCase(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = Path(folder.name).resolve()
        self.log = self.top / "log"
        (self.top / "bin").mkdir()
        (self.top / "bin/docker").write_text(FAKE)
        (self.top / "bin/docker").chmod(0o755)
        self.certificate = self.top / "ca.pem"
        self.certificate.write_text("a certificate")
        self.main = self.top / "main"
        self.main.mkdir()
        shutil.copy(ROOT / "check.sh", self.main)
        self.git("init", "-q")
        self.git("add", ".")
        self.git("-c", "user.name=Test", "-c", "user.email=", "commit", "-q", "-m", "start")

    def git(self, *args):
        code, out = run(["git", *args], self.main)
        self.assertEqual(code, 0, out)

    def check(self, checkout=None, **extra):
        """Runs check.sh as on a machine outside the container; returns code, output and docker's calls."""
        dropped = (*PROXY_NAMES, "ORRERY_IN_GATE", "SSL_CERT_FILE", "CURL_CA_BUNDLE")
        env = {k: v for k, v in os.environ.items() if k not in dropped}
        env.update(PATH=f"{self.top}/bin:{env['PATH']}", FAKE_LOG=str(self.log), **extra)
        code, out = run(["./check.sh"], checkout or self.main, env)
        calls = [json.loads(line) for line in self.log.read_text().splitlines()]
        return code, out, {call[0]: call for call in calls}

    def assert_pair(self, call, flag, value):
        self.assertIn((flag, value), list(zip(call, call[1:])))

    def bind(self, path, readonly=True):
        return f"type=bind,src={path},dst={path}" + (",readonly" if readonly else "")


class Container(ContainerCase):
    def test_given_no_proxy_when_checked_then_nothing_about_one_is_passed(self):
        code, out, calls = self.check(SSL_CERT_FILE=str(self.certificate))
        self.assertEqual(code, 0, out)
        for call in (calls["build"], calls["run"]):
            self.assertNotIn("--network", call)
            self.assertNotIn("--secret", call)
            self.assertNotIn(str(self.certificate), " ".join(call))
            self.assertFalse([a for a in call if "PROXY" in a.upper()], call)

    def test_given_a_checkout_when_checked_then_only_the_gates_folder_can_be_written(self):
        _, _, calls = self.check()
        mounts = [b for a, b in zip(calls["run"], calls["run"][1:]) if a == "--mount"]
        self.assertEqual(mounts, [self.bind(self.main), self.bind(self.main / "target/gate", readonly=False)])
        self.assertTrue((self.main / "target/gate").is_dir())
        self.assert_pair(calls["run"], "--user", f"{os.getuid()}:{os.getgid()}")
        self.assert_pair(calls["build"], "--platform", "linux/amd64")
        self.assertEqual(calls["run"][-2:], ["sha256:made-now", "./check.sh"])

    def test_given_a_linked_worktree_when_checked_then_the_common_git_folder_is_mounted_read_only(self):
        linked = self.top / "linked"
        self.git("worktree", "add", "-q", str(linked))
        code, out, calls = self.check(linked)
        self.assertEqual(code, 0, out)
        self.assert_pair(calls["run"], "--mount", self.bind(linked))
        self.assert_pair(calls["run"], "--mount", self.bind(self.main / ".git"))

    def test_given_docker_does_not_answer_when_checked_then_it_says_how_to_start_it(self):
        code, out, calls = self.check(FAKE_INFO="1")
        self.assertEqual(code, 1)
        self.assertIn("dockerd", out)
        self.assertNotIn("build", calls)

    def test_given_the_image_does_not_build_when_checked_then_it_fails_and_runs_no_older_one(self):
        self.check()
        self.log.unlink()
        code, out, calls = self.check(FAKE_BUILD="1")
        self.assertNotEqual(code, 0)
        self.assertEqual(out.splitlines()[-1], "FAILED: image")
        self.assertNotIn("run", calls)

    def test_given_the_gate_fails_inside_when_checked_then_it_fails_outside(self):
        self.assertEqual(self.check(FAKE_RUN="1")[0], 1)

    def test_given_an_argument_when_checked_then_it_is_refused(self):
        env = {**os.environ, "ORRERY_IN_GATE": "1"}
        self.assertEqual(run(["./check.sh", "lint"], self.main, env)[0], 2)


class SecurityProxy(ContainerCase):
    def test_given_a_proxy_and_a_certificate_when_checked_then_neither_is_on_a_command_line(self):
        for name in ("SSL_CERT_FILE", "CURL_CA_BUNDLE"):
            with self.subTest(name):
                extra = {n: PROXY for n in PROXY_NAMES}
                code, out, calls = self.check(**extra, **{name: str(self.certificate)})
                self.assertEqual(code, 0, out)
                for call, flag in ((calls["build"], "--build-arg"), (calls["run"], "--env")):
                    self.assert_pair(call, "--network", "host")
                    for proxy in PROXY_NAMES:
                        self.assert_pair(call, flag, proxy)
                    self.assertNotIn("hidden", " ".join(call))
                    self.assertNotIn("a certificate", " ".join(call))
                self.assertNotIn("hidden", out)
                self.assert_pair(calls["build"], "--secret", f"id=ca,src={self.certificate}")
                self.assert_pair(calls["run"], "--mount", f"type=bind,src={self.certificate},dst=/run/ca.pem,readonly")

    def test_given_a_proxy_without_a_certificate_when_checked_then_no_certificate_is_passed(self):
        code, out, calls = self.check(https_proxy=PROXY)
        self.assertEqual(code, 0, out)
        self.assert_pair(calls["run"], "--env", "https_proxy")
        self.assertNotIn("HTTPS_PROXY", calls["run"])
        self.assertNotIn("--secret", calls["build"])


if __name__ == "__main__":
    unittest.main()
