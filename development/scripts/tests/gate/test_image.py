"""The image is built from pinned parts, and the gate really runs in it."""
import os
import re
import tempfile
import tomllib
import unittest
from pathlib import Path

from support import ROOT, run

GATE = ROOT / "development/gate"
SNAPSHOT = re.compile(r"https://snapshot\.ubuntu\.com/ubuntu/(\d{8}T\d{6}Z|\$snapshot)[/ ]")
GITLEAKS = re.compile(
    r"^COPY --from=zricethezav/gitleaks:v\d+\.\d+\.\d+@sha256:[0-9a-f]{64} /usr/bin/gitleaks /usr/local/bin/$", re.M
)


def pin_findings(dockerfile, packages, toolchain):
    """Each part of the image that could change, or go unchecked, without a change in this repository."""
    both = dockerfile + packages
    bases = re.findall(r"^\s*FROM\b.*$", dockerfile, re.M | re.I)
    found = [base for base in bases if not re.fullmatch(r"FROM ubuntu:24\.04@sha256:[0-9a-f]{64}", base)]
    if not re.search(r"^ARG SNAPSHOT=\d{8}T\d{6}Z$", dockerfile, re.M):
        found.append("no dated snapshot")
    sources = re.findall(r"^.*(?:\bdeb (?:\[|http)|ubuntu\.com|debian\.org).*$", both, re.M)
    found += [line for line in sources if not SNAPSHOT.search(line.replace("${SNAPSHOT}", "$snapshot"))]
    found += re.findall(r"^ADD (?!--checksum=sha256:[0-9a-f]{64} ).*$", dockerfile, re.M)
    # The one other image that files may come from, and the one file (D-64).
    both = GITLEAKS.sub("", both)
    found += re.findall(r"COPY --from|trusted=yes|Verify-Peer|--insecure|allow-unauthenticated", both, re.I)
    if not re.search(r"[0-9a-f]{64}  rustup-init\" \| sha256sum -c -", dockerfile):
        found.append("rustup-init is not checked")
    if not re.fullmatch(r"\d+\.\d+\.\d+", tomllib.loads(toolchain)["toolchain"]["channel"]):
        found.append("no exact Rust version")
    return found


class Image(unittest.TestCase):
    def test_given_the_dockerfile_when_read_then_its_base_and_its_packages_are_pinned(self):
        dockerfile, packages = (GATE / "Dockerfile").read_text(), (GATE / "install-packages.sh").read_text()
        toolchain = (ROOT / "rust-toolchain.toml").read_text()
        self.assertEqual(pin_findings(dockerfile, packages, toolchain), [])
        archive = packages.replace("snapshot.ubuntu.com/ubuntu/$snapshot", "archive.ubuntu.com/ubuntu")
        loose = {
            "a tag": (re.sub(r"@sha256:\w+", "", dockerfile, count=1), packages, toolchain),
            "a second base": (dockerfile + "from debian:13\n", packages, toolchain),
            "files of another image": (dockerfile + "COPY --from=debian:13 /a /a\n", packages, toolchain),
            "gitleaks by tag": (re.sub(r"(gitleaks:v[\d.]+)@sha256:\w+", r"\1", dockerfile), packages, toolchain),
            "more of gitleaks' image": (dockerfile.replace("/usr/bin/gitleaks /usr", "/ /usr"), packages, toolchain),
            "no date": (re.sub(r"SNAPSHOT=\w+", "SNAPSHOT=latest", dockerfile), packages, toolchain),
            "the moving archive": (dockerfile, archive, toolchain),
            "another mirror": (dockerfile, packages + "echo deb http://mirror.example/ubuntu noble main\n", toolchain),
            "no signature": (dockerfile, packages.replace("[signed-by=", "[trusted=yes signed-by="), toolchain),
            "a download unchecked": (re.sub(r"--checksum=\S+ ", "", dockerfile), packages, toolchain),
            "rustup unchecked": (dockerfile.replace("| sha256sum -c -", ""), packages, toolchain),
            "a moving Rust": (dockerfile, packages, '[toolchain]\nchannel = "stable"\n'),
        }
        for name, texts in loose.items():
            with self.subTest(name):
                self.assertNotIn(texts, [(dockerfile, packages, toolchain)])
                self.assertNotEqual(pin_findings(*texts), [])

    def test_given_the_checkout_in_the_container_when_git_is_asked_then_it_answers(self):
        code, out = run(["git", "rev-parse", "HEAD"], ROOT)
        self.assertEqual(code, 0, out)
        self.assertRegex(out, r"^[0-9a-f]{40}\n$")
        code, out = run(["git", "ls-files", "AGENTS.md"], ROOT)
        self.assertEqual((code, out), (0, "AGENTS.md\n"))

    def test_given_the_checkout_in_the_container_when_written_to_then_it_refuses(self):
        planted = ROOT / "written-by-the-gate"
        with self.assertRaises(OSError):
            planted.write_text("")
            planted.unlink()


class SecurityImage(unittest.TestCase):
    def test_given_the_image_when_its_trusted_certificates_are_counted_then_they_are_mozillas_and_no_other(self):
        shipped = sum(1 for _ in Path("/usr/share/ca-certificates/mozilla").glob("*.crt"))
        bundle = Path("/etc/ssl/certs/ca-certificates.crt").read_text()
        self.assertEqual(bundle.count(BEGIN), shipped)
        self.assertEqual(list(Path("/usr/local/share/ca-certificates").rglob("*.crt")), [])

    def test_given_a_proxy_and_its_certificate_when_the_whole_image_is_searched_then_neither_is_there(self):
        """Without a proxy, as in CI, there is nothing to look for."""
        needles = proxy_needles(os.environ, Path("/etc/ssl/certs/ca-certificates.crt").read_text())
        if needles:
            self.assertEqual(leaks(Path("/"), needles, skip={Path("/run/ca.pem")}), [])

    def test_given_an_address_or_a_certificate_left_behind_when_searched_then_it_is_found(self):
        with tempfile.TemporaryDirectory() as folder:
            top = Path(folder)
            (top / "deep").mkdir()
            certificate = top / "ca.pem"
            certificate.write_text(f"{BEGIN}-----\nbXkgcHJveHk=\n-----END\n{BEGIN}-----\nbW96aWxsYQ==\n-----END\n")
            env = {"https_proxy": "http://proxy.example:3128", "SSL_CERT_FILE": str(certificate)}
            needles = proxy_needles(env, "bW96aWxsYQ==")
            (top / "deep/config").write_text("proxy = http://proxy.example:3128\n")
            (top / "deep/copy.pem").write_text("x\nbXkgcHJveHk=\n")
            (top / "deep/mozilla.pem").write_text("bW96aWxsYQ==")
            self.assertEqual(leaks(top, needles, skip={certificate}), [top / "deep/config", top / "deep/copy.pem"])


BEGIN = "-----BEGIN CERTIFICATE"


def proxy_needles(env, trusted):
    """The proxy's address, and the body of each certificate that is not among the trusted ones."""
    names = ("HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy")
    needles = {env[name].encode() for name in names if env.get(name)}
    if needles and env.get("SSL_CERT_FILE"):
        bodies = Path(env["SSL_CERT_FILE"]).read_text().split(BEGIN)[1:]
        bodies = [body.split("-----END")[0].split("\n")[1:] for body in bodies]
        needles |= {"\n".join(body).strip().encode() for body in bodies if "\n".join(body).strip() not in trusted}
    return needles


def leaks(top, needles, skip):
    """Every readable file under a folder that holds a needle. Other mounted folders are left out."""
    device, found = top.stat().st_dev, []
    for folder, folders, names in os.walk(top):
        folders[:] = [f for f in folders if os.lstat(os.path.join(folder, f)).st_dev == device]
        for path in (Path(folder, name) for name in names):
            if path in skip or path.is_symlink() or not path.is_file() or not os.access(path, os.R_OK):
                continue
            data = path.read_bytes()
            if any(needle in data for needle in needles):
                found.append(path)
    return sorted(found)


if __name__ == "__main__":
    unittest.main()
