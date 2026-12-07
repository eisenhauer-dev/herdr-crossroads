"""Textual workflow contract checks, not a YAML or Actions schema validator."""

from pathlib import Path
from functools import partial
from http.server import HTTPServer, SimpleHTTPRequestHandler
import os
import re
import subprocess
import tempfile
import threading
import unittest


ROOT = Path(__file__).resolve().parents[1]
WORKFLOWS = ROOT / ".github/workflows"


class CiWorkflowTests(unittest.TestCase):
    def setUp(self):
        self.workflow = (ROOT / ".github/workflows/ci.yml").read_text()

    def test_only_main_branch_pushes_trigger_not_develop_features_or_tags(self):
        push = self.workflow.split("  push:\n", 1)[1].split("  pull_request:\n", 1)[0]
        self.assertEqual(push, "    branches: [main]\n")

    def test_unfiltered_own_and_fork_pull_requests_and_manual_dispatch(self):
        events = self.workflow.split("\npermissions:\n", 1)[0]
        self.assertEqual(events, '''name: Linux

on:
  push:
    branches: [main]
  pull_request:
  workflow_dispatch:
''')

    def test_single_public_only_read_only_linux_job(self):
        header = self.workflow.split("permissions:\n", 1)[1].split("    steps:\n", 1)[0]
        self.assertEqual(header, '''  contents: read

jobs:
  linux:
    name: Linux · Build & Tests (x86_64)
    if: github.event.repository.private == false
    runs-on: ubuntu-24.04
    timeout-minutes: 30
    env:
      RUSTUP_TOOLCHAIN: "1.99.0"
''')
        self.assertEqual(re.findall(r"^  [\w-]+:$", self.workflow.split("jobs:\n", 1)[1], re.M), ["  linux:"])
        for forbidden in ["pull_request_target", "secrets.", "continue-on-error:"]:
            self.assertNotIn(forbidden, self.workflow)

    def test_checkout_is_pinned_without_persisted_credentials(self):
        self.assertEqual(re.findall(r"uses: (\S+)", self.workflow), [
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
        ])
        self.assertIn("        with:\n          persist-credentials: false\n", self.workflow)

    def test_build_and_profile_dependent_tests_use_offline_isolated_builder(self):
        package = self.workflow.split("        id: package\n", 1)[1].split("      - name:", 1)[0]
        self.assertIn("docker run --rm --pull=never --network=none --read-only", package)
        self.assertIn('--user "$(id -u):$(id -g)" --cap-drop=ALL --security-opt=no-new-privileges', package)
        self.assertEqual(re.findall(r"dst=(/[\w/.-]+)(,readonly)?", package),
                         [("/work", ",readonly"), ("/work/target", ""), ("/opt/rustup/toolchain", ",readonly"),
                          ("/cargo", "")])
        self.assertIn("--env CARGO_NET_OFFLINE=true", package)
        self.assertRegex(package, r"sh -eu -c '\n(?s:.*?)python3 scripts/third-party-notices.py --check\n"
                                  r"(?s:.*?)python3 tests/test_build_linux.py\n(?s:.*?)sh scripts/build-linux.sh\n")
        for forbidden in ("--privileged", "--device", "--cap-add", "docker.sock", "--env-file", "GITHUB_TOKEN"):
            self.assertNotIn(forbidden, self.workflow)

    def test_builder_source_is_pinned_and_signed_without_weakening_apt(self):
        builder = (WORKFLOWS / "linux-builder.Dockerfile").read_text()
        packages = (WORKFLOWS / "linux-builder-packages.sh").read_text()
        self.assertIn("ubuntu-base-24.04.5-base-amd64.tar.gz", self.workflow)
        self.assertIn("e77b6f10c2590cef872b33ee9f635a0e3fd1f57fb074c0e52b5c7f56147a0c86", self.workflow)
        self.assertLess(self.workflow.index("sha256sum --check"), self.workflow.index("docker build"))
        snapshot = "https://snapshot.ubuntu.com/ubuntu/20261207T090000Z/"
        self.assertEqual(re.findall(r"^      'deb \[signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg\] "
                                    r"(\S+) (\S+) main'", builder, re.M),
                         [(snapshot, pocket) for pocket in ("noble", "noble-updates", "noble-security")])
        self.assertIn(r"""    && (cd /var/lib/apt/lists && printf '%s\n' \
      'cdb2f31d809f589719a53c6ad15f255b27569c4059542ada282aaa21b8e164b0  snapshot.ubuntu.com_ubuntu_20261207T090000Z_dists_noble_InRelease' \
      'a94e09a801574bccf1b47d4c07ac87ef38ca2837665d8476e093370a73ec0e94  snapshot.ubuntu.com_ubuntu_20261207T090000Z_dists_noble-updates_InRelease' \
      'acca6fccffd80c2be2d0b8b121e1f8cc46db99851210132d765d4c791a394ee4  snapshot.ubuntu.com_ubuntu_20261207T090000Z_dists_noble-security_InRelease' \
      | sha256sum --check) \
    && install -d -o _apt -g root -m 0700 /var/cache/apt/archives/partial \
    && (cd /var/cache/apt/archives && sh /linux-builder-packages.sh download)
""", builder, "all pinned InRelease files must pass sha256sum before package acquisition")
        self.assertIn("ENV PATH=/opt/rustup/toolchain/bin:", builder)
        for forbidden in ("trusted=yes", "--allow-unauthenticated", "Check-Valid-Until", "--allow-downgrades"):
            self.assertNotIn(forbidden, builder)
            self.assertNotIn(forbidden, packages)

    def test_builder_installs_without_network_after_package_acquisition(self):
        builder = (WORKFLOWS / "linux-builder.Dockerfile").read_text()
        offline = "RUN --network=none sh /linux-builder-packages.sh install"
        self.assertIn(offline, builder, "a snapshot payload outage must not occur during APT installation")
        self.assertLess(builder.index("sh /linux-builder-packages.sh download"), builder.index(offline))
        self.assertIn('cp .github/workflows/linux-builder-packages.sh "$context/"', self.workflow)

    def test_all_gates_run_in_order_without_partial_keymap_flag(self):
        commands = [
            "python3 tests/test_ci_workflow.py",
            "cargo fmt --check",
            "cargo clippy --locked --all-targets -- -D warnings",
            "cargo test --locked",
            "python3 tests/test_git_hooks.py",
            "python3 tests/test_pr_source_policy.py",
            "python3 tests/test_version.py",
            "python3 tests/test_build_provenance.py",
            "python3 tests/test_install_binary.py",
            "python3 tests/test_windows_distribution.py",
            "python3 tests/test_windows_workflow.py",
            "python3 tests/test_windows_support.py",
            "python3 tests/test_setup_keybind.py",
            "python3 tests/test_distribution_helpers.py",
            "python3 tests/test_release_install_helpers.py",
            "python3 tests/test_build_linux.py",
            "sh scripts/build-linux.sh",
            'python3 -u tests/test_release_install.py target/herdr-acceptance "target/builds/${{ steps.package.outputs.artifact }}.tar.gz"',
        ]
        actual = re.findall(r"^\s+(?:run: )?((?:cargo |python3 (?:-u )?tests/|sh scripts/).*)$", self.workflow, re.M)
        self.assertEqual(actual, ["cargo --version", *commands])
        self.assertNotIn("--input-protocol", self.workflow)
        self.assertNotIn("tests/test_distribution.py", self.workflow)
        self.assertNotIn("tests/test_herdr_install.py", self.workflow)
        for preparation in [
            'rustup toolchain install "$RUSTUP_TOOLCHAIN" --profile minimal --component rustfmt --component clippy',
            "python3 -c 'import sys; assert sys.version_info >= (3, 11), sys.version'",
            "test ! -L /tmp/opencode",
            "mkdir -p -m 700 /tmp/opencode",
            "test -O /tmp/opencode && test -w /tmp/opencode",
        ]:
            self.assertIn(preparation, self.workflow)
            self.assertLess(self.workflow.index(preparation), self.workflow.index(commands[0]))

    def test_upload_only_fixed_tested_package_and_checksum_after_gates(self):
        upload = self.workflow.split("      - name: Upload tested Linux build\n", 1)
        self.assertEqual(len(upload), 2, "tested artifact upload must exist")
        self.assertEqual(upload[1], '''        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: ${{ steps.package.outputs.artifact }}
          path: |
            target/builds/${{ steps.package.outputs.artifact }}.tar.gz
            target/builds/${{ steps.package.outputs.artifact }}.tar.gz.sha256
            target/builds/${{ steps.package.outputs.artifact }}.provenance.json
            target/builds/${{ steps.package.outputs.artifact }}.link.map
          if-no-files-found: error
          retention-days: 7
''')
        package = upload[0].split("        id: package\n", 1)[1].split("      - name:", 1)[0]
        self.assertIn('version=$(python3 scripts/check-version.py)', package)
        self.assertTrue(package.endswith(
            '''          printf 'artifact=herdr-crossroads-%s-x86_64-unknown-linux-gnu\\n' "$version" >> "$GITHUB_OUTPUT"\n'''))
        self.assertNotIn("target/builds/*", self.workflow)
        self.assertNotIn("if: always()", self.workflow)
        self.assertNotIn("target/release/", self.workflow)

    def test_real_installation_precedes_upload_with_hash_pinned_herdr(self):
        reader = "python3 -B -m unittest discover -s tests -p test_pty_readers.py"
        self.assertIn(reader, self.workflow)
        self.assertLess(self.workflow.index(reader), self.workflow.index("sh scripts/build-linux.sh"))
        self.assertLess(self.workflow.index("Install and test packaged binary through real Herdr"),
                        self.workflow.index("Upload tested Linux build"))
        self.assertIn("https://github.com/herdrdev/herdr/releases/download/v0.9.5/herdr-linux-x86_64", self.workflow)
        self.assertIn("14d9e8bc8b4a9e0118d77c32266f76d461f09b40342eb23752960bd89f59929d", self.workflow)
        self.assertIn('assert hashlib.sha256(data).hexdigest()', self.workflow)
        self.assertIn('with path.open("xb") as output:', self.workflow)


class BuilderPackagesTests(unittest.TestCase):
    pool = "pool/main/g/git/git_2.43.0%2btest_amd64.deb"
    snapshot = "https://snapshot.ubuntu.com/ubuntu/20261207T090000Z/"
    name = "git_1%3a2.43.0+test_amd64.deb"
    digest = "SHA256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        (self.root / "partial").mkdir()
        self.env = dict(os.environ, PATH=f"{self.root}:/usr/bin:/bin",
                        PLAN=f"APT status text\n'{self.snapshot}{self.pool}' {self.name} 3 {self.digest}\n",
                        EXPECTED_HASH=self.digest)
        self.stub("apt-get", """printf '%s\\n' "$*" >> apt-get.log
case "$*" in *--print-uris*) printf '%s' "$PLAN"; exit "${PLAN_RESULT-0}";; esac
""")
        self.stub("apt-helper", """while [ "$1" != download-file ]; do shift; done
shift
printf '%s\\n' "$1" >> apt-helper.log
[ "$3" = "$EXPECTED_HASH" ] || exit 100
[ "$1" = "$AVAILABLE_URL" ] || exit 100
printf '%s' "${PAYLOAD-abc}" > "$2"
""")

    def stub(self, name, contents):
        executable = self.root / name
        executable.write_text("#!/bin/sh\n" + contents)
        executable.chmod(0o700)

    def packages(self, mode):
        return subprocess.run(
            ["sh", str(WORKFLOWS / "linux-builder-packages.sh"), mode], cwd=self.root, env=self.env,
            capture_output=True, text=True, timeout=10,
        )

    def test_snapshot_failure_falls_back_to_exact_archive_without_losing_cache_epoch(self):
        self.env["AVAILABLE_URL"] = "https://archive.ubuntu.com/ubuntu/" + self.pool
        result = self.packages("download")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.root / self.name).read_bytes(), b"abc")
        self.assertEqual((self.root / "apt-helper.log").read_text().splitlines(), [
            self.snapshot + self.pool, self.env["AVAILABLE_URL"],
        ])
        self.assertEqual(self.packages("install").returncode, 0)
        plan, install = (self.root / "apt-get.log").read_text().splitlines()
        transaction = (
            "install -y --no-install-recommends gcc=4:13.2.0-7ubuntu1 python3=3.12.3-0ubuntu2.1 "
            "git=1:2.43.0-1ubuntu7.5 base-files=13ubuntu10.5 "
            "gcc-13-base=13.3.0-6ubuntu2~24.04.1 gcc-14-base=14.2.0-4ubuntu2~24.04.1 "
            "libgcc-13-dev=13.3.0-6ubuntu2~24.04.1 libgcc-s1=14.2.0-4ubuntu2~24.04.1 "
            "libc6=2.39-0ubuntu8.12 libc6-dev=2.39-0ubuntu8.12 libc-bin=2.39-0ubuntu8.12 "
            "apt=2.8.4ubuntu0.1 libapt-pkg6.0t64=2.8.4ubuntu0.1 "
            "bsdutils=1:2.39.3-9ubuntu6.7 util-linux=2.39.3-9ubuntu6.7 mount=2.39.3-9ubuntu6.7 "
            "libblkid1=2.39.3-9ubuntu6.7 libmount1=2.39.3-9ubuntu6.7 "
            "libsmartcols1=2.39.3-9ubuntu6.7 libuuid1=2.39.3-9ubuntu6.7 "
            "libaudit-common=1:3.1.2-2.1ubuntu0.1 libaudit1=1:3.1.2-2.1ubuntu0.1 "
            "liblzma5=5.6.1+really5.4.5-1ubuntu0.4 libpcre2-8-0=10.42-4ubuntu2.2 "
            "libssl3t64=3.0.13-0ubuntu3.18 libsystemd0=255.4-1ubuntu8.19 libudev1=255.4-1ubuntu8.19 "
            "perl-base=5.38.2-3.2ubuntu0.7 zlib1g=1:1.3.dfsg-3.1ubuntu2.3"
        )
        self.assertEqual(plan, "-o Acquire::ForceHash=SHA256 --print-uris " + transaction)
        self.assertEqual(install, "--no-download " + transaction)

    def test_security_archive_supplies_exact_package_when_primary_and_archive_fail(self):
        self.env["AVAILABLE_URL"] = "https://security.ubuntu.com/ubuntu/" + self.pool
        result = self.packages("download")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.root / "apt-helper.log").read_text().splitlines(), [
            self.snapshot + self.pool, "https://archive.ubuntu.com/ubuntu/" + self.pool,
            self.env["AVAILABLE_URL"],
        ])
        self.assertEqual((self.root / self.name).read_bytes(), b"abc")

    def test_invalid_plan_is_rejected_before_fetching_anything(self):
        original = self.env["PLAN"]
        for invalid in (
            original.replace("snapshot.ubuntu.com", "example.invalid"),
            original.replace("pool/main/g/git", "pool/main/g/.."),
            original.replace(self.name, "../" + self.name),
            original.replace(self.digest, "MD5Sum:" + "0" * 32),
            original + original,
            "APT status text only\n",
        ):
            with self.subTest(plan=invalid):
                self.env["PLAN"] = invalid
                self.assertNotEqual(self.packages("download").returncode, 0)
                self.assertFalse((self.root / "apt-helper.log").exists())

    def test_failed_apt_resolution_is_not_used_even_if_it_printed_a_uri(self):
        self.env["PLAN_RESULT"] = "100"
        self.assertEqual(self.packages("download").returncode, 100)
        self.assertFalse((self.root / "apt-helper.log").exists())

    def test_real_apt_rejects_same_size_corrupt_payload_before_cache_promotion(self):
        source = self.root / "source.deb"
        server = HTTPServer(("127.0.0.1", 0), partial(SimpleHTTPRequestHandler, directory=self.root))
        thread = threading.Thread(target=server.serve_forever)
        thread.start()
        self.addCleanup(server.server_close)
        self.addCleanup(thread.join)
        self.addCleanup(server.shutdown)
        self.env["SOURCE_URI"] = f"http://127.0.0.1:{server.server_port}/source.deb"
        # Replace only the remote URI; real APT receives the helper's hash and destination.
        self.stub("apt-helper", """while [ "$1" != download-file ]; do shift; done
exec /usr/lib/apt/apt-helper -o Acquire::http::Proxy::127.0.0.1=DIRECT download-file "$SOURCE_URI" "$3" "$4"
""")
        source.write_bytes(b"abc")
        cached = self.root / self.name
        result = self.packages("download")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(cached.read_bytes(), b"abc")
        cached.unlink()
        source.write_bytes(b"abd")
        result = self.packages("download")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Hash Sum mismatch", result.stderr)
        self.assertFalse(cached.exists())
        self.assertEqual(list((self.root / "partial").iterdir()), [])

    def test_missing_bad_hash_or_bad_size_does_not_promote_payload(self):
        for url, expected_hash, payload in (
            ("", self.digest, "abc"),
            (self.snapshot + self.pool, "SHA256:" + "0" * 64, "abc"),
            (self.snapshot + self.pool, self.digest, "abcd"),
        ):
            with self.subTest(url=url, expected_hash=expected_hash, payload=payload):
                self.env.update(AVAILABLE_URL=url, EXPECTED_HASH=expected_hash, PAYLOAD=payload)
                log = self.root / "apt-helper.log"
                log.unlink(missing_ok=True)
                result = self.packages("download")
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(self.name, result.stderr)
                self.assertFalse((self.root / self.name).exists())
                self.assertEqual(list((self.root / "partial").iterdir()), [])
                self.assertEqual(len(log.read_text().splitlines()), 10)


if __name__ == "__main__":
    unittest.main()
