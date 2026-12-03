"""Textual workflow contract checks, not a YAML or Actions schema validator."""

from pathlib import Path
import re
import unittest


ROOT = Path(__file__).resolve().parents[1]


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
        builder = (ROOT / ".github/workflows/linux-builder.Dockerfile").read_text()
        self.assertIn("ubuntu-base-24.04.5-base-amd64.tar.gz", self.workflow)
        self.assertIn("e77b6f10c2590cef872b33ee9f635a0e3fd1f57fb074c0e52b5c7f56147a0c86", self.workflow)
        self.assertLess(self.workflow.index("sha256sum --check"), self.workflow.index("docker build"))
        self.assertEqual(builder.count("https://snapshot.ubuntu.com/ubuntu/20261015T000000Z/"), 2)
        self.assertEqual(builder.count("signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg"), 2)
        install = "apt-get install"
        self.assertIn(install, builder)
        self.assertTrue(builder.split(install, 1)[0].endswith(r"""    && (cd /var/lib/apt/lists && printf '%s\n' \
      'cdb2f31d809f589719a53c6ad15f255b27569c4059542ada282aaa21b8e164b0  snapshot.ubuntu.com_ubuntu_20261015T000000Z_dists_noble_InRelease' \
      '44ee060d339e5a3840a385273ca174eda716f44f11eb5d7e7c40e7aa72b5c074  snapshot.ubuntu.com_ubuntu_20261015T000000Z_dists_noble-updates_InRelease' \
      | sha256sum --check) \
    && DEBIAN_FRONTEND=noninteractive """),
                        "both pinned InRelease files must pass sha256sum before the first APT install")
        self.assertIn("ENV PATH=/opt/rustup/toolchain/bin:", builder)
        for forbidden in ("trusted=yes", "--allow-unauthenticated", "Check-Valid-Until", "--allow-downgrades"):
            self.assertNotIn(forbidden, builder)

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


if __name__ == "__main__":
    unittest.main()
