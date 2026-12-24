"""The image is built from pinned parts, and the gate really runs in it."""
import os
import re
import unittest
from pathlib import Path

from support import ROOT, run

GATE = ROOT / "development/gate"
SNAPSHOT = re.compile(r"https://snapshot\.ubuntu\.com/ubuntu/(\d{8}T\d{6}Z|\$snapshot)[/ ]")


def pin_findings(dockerfile, packages):
    """Each base image without a digest, and each package source that is not a dated snapshot."""
    bases = re.findall(r"^FROM .*$", dockerfile, re.M)
    found = [base for base in bases if not re.fullmatch(r"FROM ubuntu:24\.04@sha256:[0-9a-f]{64}", base)]
    if not re.search(r"^ARG SNAPSHOT=\d{8}T\d{6}Z$", dockerfile, re.M):
        found.append("no dated snapshot")
    sources = re.findall(r"^.*(?:\bdeb |ubuntu\.com|debian\.org).*$", dockerfile + packages, re.M)
    return found + [line for line in sources if not SNAPSHOT.search(line.replace("${SNAPSHOT}", "$snapshot"))]


class Image(unittest.TestCase):
    def test_given_the_dockerfile_when_read_then_its_base_and_its_packages_are_pinned(self):
        dockerfile, packages = (GATE / "Dockerfile").read_text(), (GATE / "install-packages.sh").read_text()
        self.assertEqual(pin_findings(dockerfile, packages), [])
        loose = {
            "a tag": (re.sub(r"@sha256:\w+", "", dockerfile, count=1), packages),
            "a second base": (dockerfile + "FROM debian:13\n", packages),
            "no date": (re.sub(r"SNAPSHOT=\w+", "SNAPSHOT=latest", dockerfile), packages),
            "the moving archive": (dockerfile, packages.replace("snapshot.ubuntu.com/ubuntu/$snapshot", "archive.ubuntu.com/ubuntu")),
        }
        for name, texts in loose.items():
            with self.subTest(name):
                self.assertNotEqual(pin_findings(*texts), [])

    def test_given_the_checkout_in_the_container_when_git_is_asked_then_it_answers(self):
        code, out = run(["git", "rev-parse", "HEAD"], ROOT)
        self.assertEqual(code, 0, out)
        self.assertRegex(out, r"^[0-9a-f]{40}\n$")
        code, out = run(["git", "ls-files", "check.sh"], ROOT)
        self.assertEqual((code, out), (0, "check.sh\n"))

    def test_given_the_checkout_in_the_container_when_written_to_then_it_refuses(self):
        planted = ROOT / "written-by-the-gate"
        self.addCleanup(planted.unlink, missing_ok=True)
        with self.assertRaises(OSError):
            planted.write_text("")


class SecurityImage(unittest.TestCase):
    def test_given_a_proxy_and_its_certificate_when_the_image_is_searched_then_neither_is_there(self):
        """The trusted certificates are Mozilla's and no other, whatever machine built the image."""
        shipped = sum(1 for _ in Path("/usr/share/ca-certificates/mozilla").glob("*.crt"))
        bundle = Path("/etc/ssl/certs/ca-certificates.crt").read_text()
        self.assertEqual(bundle.count("BEGIN CERTIFICATE"), shipped)
        self.assertEqual(list(Path("/usr/local/share/ca-certificates").rglob("*.crt")), [])
        proxy = os.environ.get("HTTPS_PROXY") or os.environ.get("https_proxy")
        if proxy:
            files = [p for top in ("/etc", "/opt/cargo", "/root") for p in readable(Path(top))]
            self.assertGreater(len(files), 100)
            self.assertEqual([p for p in files if proxy.encode() in p.read_bytes()], [])


def readable(top):
    return [p for p in top.rglob("*") if p.is_file() and os.access(p, os.R_OK)] if os.access(top, os.R_OK) else []


if __name__ == "__main__":
    unittest.main()
