# Local versioned release preparation

This process prepares reviewable versioned assets locally and configures
the same gates for public CI. It does not implement GitHub release automation,
publish assets, create tags, push refs, run Actions, or install/activate the plugin.
**0.3.1 is released** for all four targets as the regular
[Latest release](https://github.com/eisenhauer-dev/herdr-crossroads/releases/tag/v0.3.1)
(published 2026-11-10 at 12:44:16Z), with the disclosed Windows compatibility and
provenance limits. The local package/manifest version is **0.4.0**, not yet published.
The 0.3.1 release includes cross-platform `setup-keybind` dispatch and viewport-only
wheel scrolling.
The default branch additionally contains a post-tag, Python-only Windows ACL
append fix; the [checkpoint below](#post-tag-windows-helper-checkpoint) distinguishes
that fix from immutable release content. Existing 0.3.1 binaries need updated
helper scripts, not a rebuild; 0.3.0 binaries require an upgrade for dispatch.
**0.3.0**, published 2026-11-09, remains a regular release but is no longer Latest.
Never replace published assets or move their tags. This documentation grants no
new merge, tag or publication approval. Dated preparation sections below preserve
their historical receipts and open-gate status, not current release availability.
The historical `0.1.0` first regular Linux release was for
`x86_64-unknown-linux-gnu` only. On 2026-10-16, explicit user approval authorized
tag `v0.1.0` at reviewed source `490b0d74dc866b6ed83786f7aaa5657c35db5c51` and
publication as the regular [Latest release](https://github.com/eisenhauer-dev/herdr-crossroads/releases/tag/v0.1.0),
not a prerelease, with exactly four reviewed clean CI assets.

- [Fresh CI artifact verification](builds.md#regular-010-public-pipeline-evidence)
  and all four public-download hash comparisons passed. The local binary with
  personal build paths was not published; historical assets were not reused.
- [Public installation](installation.md#regular-010-public-installation) passed:
  release-tag-verified, source-SHA-pinned native navigation, plus separate unpinned
  CLI installation from merged main. No `0.1.0` second-runtime upgrade cycle was tested.
- PR #10 merged as `9ed72efed62672a1cee087bb9d3e353cce52276b`; its tree
  `a18018e4a56c60d7ba814e6e44a6de2d0a595db2` matches reviewed release source.
- Future commits, tags, pushes, CI execution and publication require their own
  approvals; this completed publication grants no standing authorization.

The completed historical public installation,
update and return test used `0.0.1 → 0.0.2 → 0.0.1`, with each version built and
checked independently. Test publications should be marked as GitHub prereleases;
their canonical versions remain stable `X.Y.Z`. A GitHub
prerelease flag does not change the canonical `X.Y.Z` version accepted by the tools.
Historical `0.1.0` evidence below is not proof for the new regular release, even
though the version matches. Fresh local and CI runs generated their own
build/map/archive evidence despite matching historical binary hashes from unchanged
toolchain/dependencies and Rust source/version; never rename or reuse historical assets as a new release.

On 2026-10-16, reviewed source `1610de9c969a487bb639881cd0c71fe1ee0e3ee2`
was published as the non-latest
[v0.0.1 prerelease](https://github.com/eisenhauer-dev/herdr-crossroads/releases/tag/v0.0.1)
with the exact four assets recorded in
`target/public-pipeline/38867597394/release-trial.json`. Its isolated Herdr 0.9.5
public CLI-install and pinned native single-version tests passed; all four public
downloads matched the approved hashes, and
[main CI run 38871442877](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/38871442877)
passed. Reviewed source `c24df0876dae2a219bb833695829f7dc99433ae2` was subsequently
published as the retained non-latest
[v0.0.2 prerelease](https://github.com/eisenhauer-dev/herdr-crossroads/releases/tag/v0.0.2),
with exactly four [reviewed clean CI assets](builds.md#current-002-public-pipeline-evidence).
The local 0.0.2 binary contained personal build paths and was not published.
Both prereleases remain available with their own four assets. The actual
[public install/update/return cycle](installation.md#public-installupdatereturn-cycle)
passed with Herdr 0.9.5 on 2026-10-16: unpinned initial main
`24e60502de675ca1d6d501ae1cc03421276a03c4`, actual unpinned update to merged main
`80a15b34bbfc247b26f8f9737e8d84ba76a71e1d` (tree exactly matching reviewed 0.0.2
source), and pinned return to the 0.0.1 release SHA. The primary manually confirmed
the authorized transition only after initial navigation, maintaining the required
external main freezes. Native navigation, notices, no Rust/Cargo, config retention,
uninstall, owned shutdown and temporary cleanup all passed; receipts are
`target/public-cycle/acceptance.json` and `target/public-cycle/main-transition.json`.

Both required PR #8 checks passed, including the actual internal-positive source
policy run. The live fork-negative test was expressly waived, not executed.
The 0.0.2 Linux gates passed on attempt 2 after an unchanged transport fixture
failed with `ExecutableFileBusy` rather than expected `Other`; neither assertions
nor gates changed, and the root cause remains uncertain. The historical policy
behavior-RED timing gap and glibc DSC-signature limitation remain. Post-merge
[main CI run 38878662737](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/38878662737)
passed in 4m 5s at exact merged commit `80a15b34bbfc247b26f8f9737e8d84ba76a71e1d`,
including formatting, Clippy, Rust/helper tests, the builder-profile gate, build,
all four full PTYs, packaging and upload. These are test-version results, not the
fresh gates or separate publication approval for the regular `0.1.0` release above.

## 0.4.0 local preparation

The Cargo manifest, lock entry and plugin manifest agree on `0.4.0`. The
refreshed canonical notice differs from the published 0.3.1 notice. The
installer requests assets for its checkout's version and checks their notice
bytes against that checkout; neither older archives nor renamed copies are
valid substitutes. Keep `v0.3.1` and its assets unchanged. Do not promote this
checkout to the public default branch until matching public 0.4.0 assets are
available, the final tree and assets have passed independent review and native
CI on all four targets, and the separate remote actions have been approved.
For local install verification, use freshly built assets in a trusted local
directory, not the public download route.

On 2026-12-07, the refreshed Ubuntu builder reproduced the notice byte for byte
and packaged Linux x86_64 `0.4.0` after all four full PTYs passed. Isolated
Herdr 0.9.5 install/reinstall, installer rejection checks and all four
installed-binary PTYs passed with that local archive. This is not hosted CI or
public-install evidence.

<a id="031-current-preparation"></a>

## 0.3.1 release and subsequent source update

The `v0.3.1` Cargo manifest, lock entry and plugin manifest declare `0.3.1`.
The published release has archive, checksum, provenance and link-map assets for
all four targets (16 assets). Its preparation added no dependencies. The release
and subsequent source updates include:

- The native `--setup-keybind` dispatcher for the explicit global action on
  Linux/macOS/Windows: `python3` on Unix, `python` on Windows, both **3.11+**.
  Windows selects `crossroads-windows`. The matching new binary, manifest and
  helper are required; changing the manifest alone cannot update a 0.3.0 binary.
- The **post-tag source-only** [Windows config ACL preservation fix](installation.md#keyboard-launch-setup):
  auto-inherited descriptors retain staged replacement and exact staging/final
  security checks with recovery-file retention on partial failures. Legacy and
  protected non-auto-inherited descriptors use exclusive-handle append without
  replacing the file or changing its ACL. Handled append failures roll back only
  a verified suffix or report manual recovery; in-place append is not atomic or
  power-loss safe. An already-configured binding is a no-op on either path.
- Viewport-only wheel scrolling in pane tables, Help and Themes, including search
  and table previews: selection, filters, pending theme and host focus are retained,
  and scrolling clamps rather than wraps. Hover still highlights without activation;
  keyboard input resumes selection-following. See [mouse controls](keymaps.md#mouse-controls).
- The disabled-by-default [Windows Schannel revocation workaround](installation.md#optional-windows-schannel-revocation-workaround),
  with its explicit security trade-off; it is not part of the immutable 0.3.0 installer.

Current source builds also include the [Agents view](keymaps.md#agent--agent-pane-navigation),
with agent cards, live status filtering, and blocked agents shown above unblocked
agents. Use `--agent` for a direct start or `a`/`s` to switch between Panes and
Agents. Space switches between the theme list and preview without saving.
These source changes and the [new demo](../README.md#crossroads-demo---voiceover-by-elevenlabsio)
do not update the published 0.3.1 binaries or establish native release acceptance.

The [0.3.0 manual checklist](#030-manual-release-checklist) is retained as a
historical process template, not authority to republish either release. Each new
candidate requires its own final-tree native CI for `x86_64-unknown-linux-gnu`,
`aarch64-apple-darwin`, `x86_64-apple-darwin` and `x86_64-pc-windows-gnu`:
**16 assets**, one `.tar.gz`,
`.tar.gz.sha256`, `.provenance.json` and `.link.map` per versioned target stem.
Inspect exact archive members, checksums, canonical notice bytes, tested binary/map
bindings, source identities and platform-specific provenance/attribution for each.
Do not rename historical assets or alter published **v0.3.0**, its tag or binaries.

**Pre-publication receipt (2026-11-10):** native CI passed for source
`f7101d454f583ce9962c98f4256bcddb9692460a`:
[Linux run 42800411616](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42800411616)
(7m 36s),
[Windows run 42800411454](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42800411454)
(4m 12s), and
[macOS run 42800411473](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42800411473)
(ARM 12m; Intel 15m 38s). Their actual checkout was
`2212a5c4c642fea8c432b5558d546e4be1306012`, whose tree
`813c36b7bcc41069ffb46446527d4e19c97b8018` equals that source's tree.
Static inspection passed for all 16 assets: exact four-member archives, canonical
notices, checksums, tested binary/map and source bindings, platform headers and
provenance/attribution. The archive SHA256 receipts are:

| Target | Archive SHA256 |
| --- | --- |
| `x86_64-unknown-linux-gnu` | `93550133655b39525a18db26b407ef34730bbfed029f2401a1704d96bd429ede` |
| `aarch64-apple-darwin` | `f769c25cbb9f19d3366f15dc535c94c96b7873e5e9e6a9dcccd7c92c6cbb7f3f` |
| `x86_64-apple-darwin` | `f12f2bd7d6e56472489f76c0b440176cc629d61e8db8354201ccd04aacf44ed0` |
| `x86_64-pc-windows-gnu` | `d38278985f5f61b07dd849df6d1cd4f687510fbcbc2c55f027c1b346936e4e54` |

For that source and Linux CI archive, independent isolated install/reinstall with
real Herdr **0.9.5**, all four installed-binary PTYs and installer rejection checks
passed. Independent combined review of that source completed with only the
documentation-status inconsistency corrected here; no production, test or licensing
blocker was found. At that checkpoint, primary acceptance and separate
merge/tag/publication approval remained pending; the subsequent publication is
recorded above. These dated receipts do not validate later changed trees or
establish a post-publication public-download/install run. The ignored
`target/release-0.3.1-notes.md` was a local draft, not the public release-notes route.
Historical Windows testing waivers remain
waivers, not Windows 10/11 certification or proof of this candidate's execution;
retain disclosed runtime/provenance limits without silently rewriting old receipts.

### Post-tag Windows helper checkpoint

On 2026-11-10, [PR #20](https://github.com/eisenhauer-dev/herdr-crossroads/pull/20)
merged to main at 14:23:01Z as `8d23532`; its tree equals local
`develop@fa83bf4a858b83a62c7ea6363c29227445fbf434`. Its only production change is
`scripts/windows-files.py`: legacy/protected non-auto-inherited configs use an
ACL-preserving append instead of being refused. It does not change Rust binary
behavior or retroactively alter the `v0.3.1` source tag/assets. The 0.3.1 dispatcher
loads `scripts/setup-keybind.py` at runtime, which loads `scripts/windows-files.py`.
Update the actual managed or linked plugin checkout's scripts for this fix; an
existing 0.3.1 binary does not need rebuilding. An immutable `--ref v0.3.1` install
retains the earlier helpers, while the unpinned default-branch route includes the fix.

The owning session verified all five required PR checks as **SUCCESS** for that
head (not a claim that CI directly checked out the head rather than a PR merge):

| Check | Receipt | Result |
| --- | --- | --- |
| Windows GNU | [42831284072](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42831284072) | Passed, 3m26s; native helper/build/installed-byte acceptance gate |
| Linux | [42831283908](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42831283908) | Passed, 8m12s |
| macOS ARM64 / Intel | [42831283940](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42831283940) | Passed, 10m9s / 12m30s |
| PR policy | [42831283907](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42831283907) | Passed |

The user separately reported successful setup and `prefix+f` popup launch from
an updated Windows source/linked checkout that day, after choosing Herdr's menu
**Reload config**. The action log showed `succeeded`, exit 0, empty stderr and
`Added prefix+f` at the expected `AppData/Roaming/herdr/config.toml` path. Exact
Windows version/build and a per-function checklist were not recorded. This is
bounded user-reported live evidence, not managed-install acceptance, Windows 10/11
certification or private UCRT compatibility proof. No public release assets were
reverified or live Herdr commands executed by this documentation audit; original
provenance flags, attribution limits and historical receipts remain unchanged.

## 0.3.0 local preparation

**Historical pre-publication record:** this section and its dated subsections
describe 0.3.0 preparation, not the current manifest or remaining release status.
At that checkpoint, the canonical Cargo manifest, unique lock entry and plugin
manifest agreed on `0.3.0`. Preparation covers Linux x86_64 glibc, native Apple Silicon and Intel
macOS, and native Windows x86_64. This is not four-platform support or release
approval. Runtime code, dependencies, installer policies and CI gates are unchanged
by the version bump. macOS retains minimum **15.0**; Linux retains its existing
glibc evidence limits, not a new minimum-runtime guarantee.

Each target must produce its own fresh version-named archive, checksum, provenance
and link map, binding the exact tested binary and source. Do not rename historical
0.1.0/0.2.0 assets or copy their hashes as 0.3.0 proof. Fresh Linux packaging and
isolated installation, native macOS/Windows candidate gates, artifact-specific
attribution review, independent combined review and primary acceptance remain
separate from this version/docs preparation. Windows provenance must retain
`preparation_only: true` and `distribution_approved: false`; the first GNU native
preparation passed at the `b5a86ed` source tree, but the added full ZPL notices
require fresh final-tree packages. Distribution approval remains open. Additional Windows 10/11 managed-install/live-popup testing was
explicitly waived by the user on 2026-11-04, not performed or certified.
The Windows collector now uses GNU ld map/double-trace evidence and `objdump`
PE imports, binding actual tool/input hashes to the tested binary. Its
[GNU contract and licensing limits](builds.md#windows-gnu-toolchain-and-attribution)
now include native Windows Server 2025 execution and offline tool/input archive
hash correspondence, not Windows 10/11 certification or exact source/patch proof.
Historical MSVC receipts remain unchanged.

The local release-notes draft is `target/release-0.3.0-notes.md`, an ignored
preparation artifact, not published release notes. No release date, tag, public
asset URL or certification is established. Keep the published Linux/macOS
`--ref v0.2.0` fallback: this checkout's default installer requests 0.3.0 and has
no public assets yet. Do not advance the public default branch without matching
approved assets or a separately approved controlled publication window. Merge,
tag, push and publication are not authorized by local preparation.

### Local 0.3.0 Linux verification

On 2026-11-02, the local `develop` checkout at `9d1660a` plus the uncommitted
0.3.0 preparation changes passed `cargo fmt --check`, all 293 Rust tests,
21 Linux build-helper tests and 12 portable macOS build-helper tests. These
macOS helper tests use fixtures; they are not native macOS candidate evidence.

`sh scripts/build-linux.sh` produced a fresh Linux 0.3.0 archive after all four
complete PTYs passed. Archive members, inner/outer checksums, notice bytes and
binary/map provenance hashes were checked. The archive SHA256 is
`540b52a41367cb8acef007dca55d0f64ca42c6786614ecf6dde8e98b7ad4b4d6`;
the binary SHA256 is
`b3f1551bc57c6447511df9ffad306ac73859138e9700c0d9a06644b7ec0f3ebf`.
The isolated `tests/test_release_install.py` gate with the CI-pinned Herdr 0.9.5
executable passed install/reinstall, all four installed-binary PTYs and rejection
checks without personal configuration activation. These are local dirty-checkout
results, not clean CI release assets, publication approval or evidence for other
targets. Later native candidate evidence and the Windows testing waiver are
recorded below; Windows licensing remains outstanding.

### Fresh 0.3.0 CI preparation

On 2026-11-04, all five checks for `develop@676c087` passed: Linux 7m43s,
Windows 3m46s, macOS ARM64 9m47s, macOS Intel 14m05s and PR policy 4s.
[Linux run 41830572308](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/41830572308),
[macOS run 41830572225](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/41830572225)
and [Windows run 41830572270](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/41830572270)
produced fresh 0.3.0 packages after their native build/acceptance/install gates.
The four downloaded archives passed historical member, checksum, notice and binary/map
provenance inspection. The Windows archive's CRLF `LICENSE` does not match the
canonical LF checkout now pinned by `.gitattributes`; it is unsuitable for the
final byte-exact notice policy. Retain these assets and source receipts as
historical evidence without rewriting them; require fresh final-tree packages.
Mac binaries were inspected structurally on Linux with the
documented macOS 15.0 minimum modeled; their native execution evidence is the CI,
not that local inspection. See the [Windows attribution receipt](builds.md#msvc-and-sdk-attribution-gate)
for exact source identity, versions, hashes and remaining gaps. These are CI
preparation assets, not published releases. Windows licensing remains open;
the additional runtime testing waiver below is not execution evidence.

<a id="latest-candidate-evidence-and-testing-acceptance"></a>

### Earlier candidate evidence and testing acceptance

The owning session supplied these 2026-11-04 receipts for
`develop@8df685c99314034ad06cf30116734221059f9d97`, exactly one commit above
`main@46f2e136e131b790ae415dde0ae4a029785646c0`:

| Check | Receipt | Result |
| --- | --- | --- |
| Linux | [41863128541](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/41863128541) | Passed, 7m02s |
| Windows | [41863128738](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/41863128738) | Passed, 3m11s |
| PR policy | [41863125457](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/41863125457) | Passed, 4s |
| macOS Intel | [41863128535, attempt 2, job 126710038448](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/41863128535/job/126710038448) | Passed, 15m33s; full native/package/isolated real-Herdr install/upload |
| macOS ARM64 | [41863128535, attempt 3, job 126740988873](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/41863128535/job/126740988873) | Passed, 9m41s; final retry SUCCESS |

ARM64 attempt 2 job `126710037698` was cancelled before runner acquisition:
“The job was not acquired by Runner of type hosted even after multiple attempts”.
The supplied final attempt 3 result is **SUCCESS**, with Intel's earlier 15m33s
success retained. These receipts cover `8df685c`, not the subsequent GNU migration.
The inspected four-target packages in
`target/ci-0.3.0-676c087` retain their earlier source/run identities; they are not
assets for `8df685c` or the final tree.

The user explicitly accepted the existing Windows tests as sufficient:
“Die Tests auf Windows wurden bereits ausreichend durchgeführt. Das passt also.”
This waives additional Windows 10/11 managed-install/live-popup testing for this
preparation. It is not a new run, Windows 10 evidence, full-feature certification,
licensing clearance or release approval. The earlier physical Windows 11 report
and native Windows Server fake-host receipts keep their original scope. Historical
provenance `open_gates` records and preparation/distribution flags are unchanged.

The GNU collector, notices, workflow and docs changes after `8df685c` are not covered by that historical exact-SHA CI.
Unchanged production evidence is reused only within its recorded scope; fresh CI
against the final reviewed tree, including the newly selected Windows collector
regressions, remains required. These supplied receipts were not independently
re-fetched during this local documentation update.

### First GNU success and four-target preparation

The owning session supplied final **SUCCESS** receipts on 2026-11-05 for head
`b5a86edf926adc60c61ac33b274a598d2a93a702`:

| Check | Receipt | Result |
| --- | --- | --- |
| Linux | [42105384869, job 127518713986](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42105384869/job/127518713986) | Passed, 7m37s; package, isolated real-Herdr install, upload |
| Windows GNU | [42105384867, job 127518713737](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42105384867/job/127518713737) | Passed, 3m13s; package, installed-byte fake-host acceptance, upload |
| macOS ARM64 | [42105385111, job 127518715535](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42105385111/job/127518715535) | Passed, 10m30s; package, isolated real-Herdr install, upload |
| macOS Intel | [42105385111, job 127518715846](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42105385111/job/127518715846) | Passed, 15m45s; package, isolated real-Herdr install, upload |
| PR policy | [42105382172](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42105382172) | Passed |

The actual artifact source is synthetic PR merge
`1f94ad40f2fd8ce961a2d616651189b046cf3b48`, not a direct HEAD checkout.
The owning session verified its tree
`71ac34ecbda20d50ca6f8f9f29ab5253d1a97b1d` equals the branch head's tree, with
base `46f2e136e131b790ae415dde0ae4a029785646c0` and head `b5a86ed` as parents.
The first GNU Windows success ran on Windows Server 2025 `10.0.26100`, with 61
passing tests in nine selected Rust groups, all nine isolated ConPTY acceptance
cases twice and eleven distribution checks. It is neither the entire Cargo
suite nor real-Herdr Windows integration or Windows 10/11 certification.
See [the artifact hashes, member attribution and offline archive comparison](builds.md#first-successful-gnu-preparation).
These CI receipts are supplied evidence, not independently re-fetched here.

The prior-notice `b5a86ed` assets remain immutable. They **lack the full root
MinGW ZPL notices now added**; fresh final-tree CI and all four packages are
required after that correction. The 82-package union and earlier license bytes
remain unchanged. Offline correspondence of all 19 reported MinGW tool/input
hashes to a public archive does not prove historical download identity, complete
installed-tree identity, source base/patch state or reproducibility. Original
provenance `installed_archive_identity: null` and preparation/distribution flags
are not rewritten. Private UCRT Windows 10/11 compatibility, independent combined
review, primary acceptance and explicit distribution/release approval remain open.

## Windows release boundary

The Windows workflow/helper prepare evidence and never publish or certify assets;
Windows GNU assets have since been published in 0.3.0 and 0.3.1. Publication does
not convert preparation-only provenance into Windows 10/11 certification. The
following is historical gate progression, not current release availability.
The first two native Windows CI attempts reached the 30-minute
job timeout. The third (`343144f`, run `39603155778`) failed in 2m 50s at the initial
console-mode check, with bounded cleanup/fail-fast and no artifact upload. There
was no native Windows GREEN at that checkpoint. The fourth (`bcbd93e`, run `39605428457`) passed
the standard-handle/redirected-parent and exact console-restoration checks, then
failed a raw styled-label assertion in 3m 38s with clean teardown and no artifacts.
Run `39614583553` (`6623013`) passed the styled-label assertion and earlier console,
focus, reconnect and noninteractive checks, then failed in 2m 56s on a stale
resize-message expectation despite the correct minimum/actual-size notice.
Supplied [run 39617733551](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/39617733551)
at `b536649` passed all seven native acceptance tests, including resize/close and
theme save/replace/reopen/Auto removal, then failed the distribution suite's
pinned-directory rename assertion; that failed run did not reach installed-binary
acceptance. The later [run 39619790130](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/39619790130)
at head `6c464a7` completed successfully on 2026-10-21: all seven acceptance checks
passed against both final-linked and installed bytes, and all ten distribution
checks passed. Exact artifact verification also passed; the
[historical artifact receipt](builds.md#successful-windows-preparation-evidence)
retains preparation-only provenance and limited retention, not release approval.
Those historical versioned outputs use **0.2.0** and must not be relabeled.
Fresh local preparation derives **0.4.0** names from the current canonical version;
that does not verify new assets. See [the exact helper and artifact contract](builds.md#windows-preparation-not-certification).

Historical MSVC pipeline success and exact artifact verification are recorded above.
For a new Windows candidate, gates still include
[fresh final-notice GNU packages and linked-input attribution review](builds.md#windows-gnu-toolchain-and-attribution),
independent combined review and primary acceptance. Additional Windows 10/11
managed-install/live-popup testing is waived as recorded above, not certified. The helper's
fake-host ConPTY/named-pipe and installer-byte checks are **not** actual Herdr
managed-install/live-popup integration. Separately, the user reported successful
basic source-build/link/live-popup use with Herdr 0.9.5 on a physical Windows 11
PC on 2026-10-28; the exact OS build and per-function checklist were not recorded.
That report does not certify all features, Windows 10 or managed installation,
and does not close the attribution gate or approve a release. Current host keybinding
setup supports Windows and selects `crossroads-windows`; the later 2026-11-10
setup/reload/launch report above remains separately bounded. Reconcile those
[launch limits](installation.md#windows-preparation-limitations) before acceptance.
Version changes, remote actions and release/publication approval remain separate.

The 0.2.0 gate checklist and dated receipts below describe the earlier macOS
release preparation, not remaining Windows acceptance or authority to release again.

## Version and asset contract

`python3 scripts/check-version.py` reads the checkout's `Cargo.toml`, the unique
`herdr-crossroads` package entry in `Cargo.lock`, and `herdr-plugin.toml`. It prints
one agreed version or fails with no version output. Read/parse errors, missing
fields, duplicate/missing lock entries, mismatches, and non-string versions fail.
Only canonical stable `X.Y.Z` with ASCII digits and no leading zeroes is supported;
prereleases and build-metadata suffixes are deliberately excluded. These checks
prevent version data from becoming shell commands or traversing artifact paths.
The separate [binary installation hook](installation.md) reuses this checker
without invoking Rust/Cargo. It requires Python 3.11+ standard library only;
an explicit trusted local asset directory selects offline installation, otherwise
the prepared route downloads the exact version from GitHub Releases. Publication
of both test prereleases and execution of the full public cycle are recorded
above; this verified test cycle is not regular-release approval.

For current local `0.4.0` preparation, each of `x86_64-unknown-linux-gnu`,
`aarch64-apple-darwin`, `x86_64-apple-darwin`, and `x86_64-pc-windows-gnu`
produces four distinct assets: 16 target-specific names if all four gates pass,
not a claim that those assets exist or are approved. Linux example:

```text
target/builds/herdr-crossroads-0.4.0-x86_64-unknown-linux-gnu.tar.gz
target/builds/herdr-crossroads-0.4.0-x86_64-unknown-linux-gnu.tar.gz.sha256
target/builds/herdr-crossroads-0.4.0-x86_64-unknown-linux-gnu.provenance.json
target/builds/herdr-crossroads-0.4.0-x86_64-unknown-linux-gnu.link.map
```

New Unix builds' tar contains the exact tested executable, preserving its executable mode,
`herdr-crossroads.sha256`, the project's `LICENSE`, and `THIRD-PARTY-NOTICES.md`.
The installer requires all four files and retains both notices beside the binary.
The already-published `v0.1.0` archive still contains `THIRD-PARTY-NOTICES.html`;
it is not replaced or relabeled by this conversion. New 0.4.0 builds are
separate; never replace published assets. When the checkout version is 0.1.0, the
installer accepts only the exact historical HTML paired with the pinned equivalent Markdown;
[installation](installation.md#validation-and-failure-behavior) specifies the hashes
and unchanged negative checks. Old pinned checkouts continue installing HTML.
Ownership is normalized to numeric root. Both
checksum entries use portable filenames. SHA256 detects corruption, not asset
authenticity or publisher identity. See [builds](builds.md) for prerequisites,
failure/stale-output behavior, extraction checks, and installation limitations.
Windows uses `herdr-crossroads.exe` and `herdr-crossroads.exe.sha256` instead;
the [Windows contract](builds.md#windows-preparation-not-certification) remains
preparation only, with the same two notice files.

## 0.3.0 manual release checklist

**Historical checklist:** 0.3.0 is already published; its publication-window and
fallback statements below describe that preparation. Do not rerun it against the
immutable tag/assets. Future releases need new identities and separate approvals.

This reuses the 0.2.0 manual process below; it is a checklist, not authorization or
release automation. Stop on any identity/hash mismatch or unresolved release gate.

1. Freeze the final independently reviewed tree and record full head/tree IDs,
   base and actual CI checkout/merge identities. Preserve the completed ARM64 retry receipt;
   run fresh final Linux, native ARM64/Intel macOS and Windows CI with every existing
   gate/deadline retained. Require the Windows workflow's collector regression suite.
   Record the Windows testing waiver separately from executed checks.
2. Download fresh successful assets for that tree, not the retained `676c087`
   packages. Require exactly these **16 filenames** (four suffixes per target):

   ```text
   herdr-crossroads-0.3.0-x86_64-unknown-linux-gnu.tar.gz
   herdr-crossroads-0.3.0-x86_64-unknown-linux-gnu.tar.gz.sha256
   herdr-crossroads-0.3.0-x86_64-unknown-linux-gnu.provenance.json
   herdr-crossroads-0.3.0-x86_64-unknown-linux-gnu.link.map
   herdr-crossroads-0.3.0-aarch64-apple-darwin.tar.gz
   herdr-crossroads-0.3.0-aarch64-apple-darwin.tar.gz.sha256
   herdr-crossroads-0.3.0-aarch64-apple-darwin.provenance.json
   herdr-crossroads-0.3.0-aarch64-apple-darwin.link.map
   herdr-crossroads-0.3.0-x86_64-apple-darwin.tar.gz
   herdr-crossroads-0.3.0-x86_64-apple-darwin.tar.gz.sha256
   herdr-crossroads-0.3.0-x86_64-apple-darwin.provenance.json
   herdr-crossroads-0.3.0-x86_64-apple-darwin.link.map
   herdr-crossroads-0.3.0-x86_64-pc-windows-gnu.tar.gz
   herdr-crossroads-0.3.0-x86_64-pc-windows-gnu.tar.gz.sha256
   herdr-crossroads-0.3.0-x86_64-pc-windows-gnu.provenance.json
   herdr-crossroads-0.3.0-x86_64-pc-windows-gnu.link.map
   ```

3. Record all outer SHA256s, verify archive/inner checksums, exact four-member
   contracts and byte-exact notices against the frozen source (`LICENSE` must be
   LF on every target; preserve vendor notice bytes under the existing `-text` policy).
   Bind exact tested binary/map hashes and clean source identities in provenance;
   inspect platform headers, system/link inputs and notices as in the 0.2.0 gates.
   Resolve actual GNU startup/runtime/member attribution and applicable licensing
   before distribution; verify system-only PE imports and the bounded builder-security
   exception. Historical MSVC receipts are not GNU evidence; do not silently flip `preparation_only` or
   `distribution_approved`. Never replace tested bytes by signing/stripping/rebuilds.
4. Finalize release notes from `target/release-0.3.0-notes.md`, including platform
   limits and explicit waivers. Obtain independent combined Code/Tests/Docs review
   and primary final acceptance of the exact tree, notes and 16 asset hashes.
   Any later change requires reconciliation and relevant rechecks.
5. Obtain separate explicit approvals for push, merge, tag `v0.3.0` at the approved
   source and manual publication with the exact assets/notes. Coordinate and approve
   the default-branch/asset publication window: default HEAD requests its own version,
   so do not expose 0.3.0 without matching assets outside that controlled window.
   Record merged main and tag identities separately; require approved tree equality.
   No automation or remote branch-protection change is part of this checklist.
6. After publication, download all 16 public assets and compare approved hashes;
   verify the public pinned and default install routes in isolated environments,
   with installed binary/notices/hash checks on each native target. These later
   public-install checks are not proved by local-fixture CI or the Windows waiver.
   Keep v0.1.0/v0.2.0 immutable. On failure stop rollout, record the failure and seek
   approval for corrective remote actions; retain the Linux/macOS
   `herdr plugin install eisenhauer-dev/herdr-crossroads --ref v0.2.0` fallback.
   There is no published Windows fallback; do not claim one.

## 0.2.0 manual release gates

**Historical checklist:** 0.2.0 was subsequently published. Statements about
missing assets/fallbacks and pending checks below retain their original scope.

1. Freeze the reviewed candidate source/tree and record its full commit identity.
   Run complete final Linux, native Apple Silicon and native Intel CI against that
   candidate, including packaging/provenance/notices and the real-Herdr isolated
   installation gate before upload. [Current candidate CI passed on all three
   targets](builds.md#current-020-three-platform-ci-evidence), with tested synthetic
   merge/tree identity recorded separately from the candidate head. Earlier green
   `6f91a3f` runs alone do not prove these later changes.
2. Independently inspect the exact uploaded archives, checksums, binary/map hash
   bindings and source identities for all three targets. Review Linux ELF/system
   provenance without dropping existing license evidence; review Darwin active
   Cargo notices, actual map inputs, SDK/toolchain/load commands, external system
   dylibs and ad-hoc signature evidence. Both Darwin assets must declare minimum
   macOS **15.0**; no Developer ID/notarization is provided. Publish only the exact
   tested binaries: never substitute a post-test signing/stripping build or stale
   assets from another source/version/run. The current downloaded assets passed
   [checksum/contract/hash and static Mach-O checks](builds.md#current-020-three-platform-ci-evidence); this is
   self-check evidence, not independent review approval.
3. Obtain independent combined Code/Tests/Docs review approval and final primary
   acceptance. The true macOS Herdr live-popup gate was explicitly **waived, not
   performed**; automated installation/distribution was **not waived**. Neither
   Rosetta execution nor public 0.2.0 asset downloading has been proven.
4. Separately approve each push, merge, tag and manual publication action. Record
   the release candidate/tag source identity separately from merged main's actual
   commit; a merge SHA may differ even when trees match. Require the final tested
   tree/asset identities to match the approved release; reconcile and recheck any
   substantive final source changes. No release automation or remote branch-rule
   change is part of this preparation.
5. Coordinate default-branch deployment with matching approved assets: the normal
   `herdr plugin install eisenhauer-dev/herdr-crossroads` checks out default HEAD
   and requests that checkout's version. Do **not** advance it to 0.2.0 with assets
   missing unless a separately approved controlled publication window handles the
   gap. Keep the pinned Linux fallback `--ref v0.1.0` explicit; there is no published
   macOS fallback. After approved publication, separately verify all public asset
   hashes and the public download/install route. Local-fixture CI cannot replace
   that later gate. Keep v0.1.0 and its historical evidence immutable.

## Local preflight and review

Run from the repository root with already-installed tooling, cached dependencies,
and system inputs that exactly match one of the
[reviewed Linux builder profiles](builds.md#build-and-verify-locally).
The workflow test requires `/usr/lib/apt/apt-helper` and permission to bind a
local HTTP server to `127.0.0.1` on an ephemeral port.

```sh
export CARGO_NET_OFFLINE=true
python3 scripts/check-version.py
python3 tests/test_ci_workflow.py
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
python3 tests/test_git_hooks.py
python3 tests/test_pr_source_policy.py
python3 tests/test_version.py
python3 tests/test_build_linux.py
python3 tests/test_build_macos.py
# Run the provenance fixtures on the host with HOME outside /tmp/opencode.
# The packaging container uses that directory as HOME, changing the expected paths.
python3 tests/test_build_provenance.py
python3 tests/test_windows_provenance.py
python3 tests/test_windows_workflow.py
python3 tests/test_windows_process.py
python3 tests/test_windows_distribution.py
python3 tests/test_install_binary.py
python3 tests/test_distribution_helpers.py
python3 tests/test_release_install_helpers.py
python3 tests/test_notices.py
sh scripts/build-linux.sh
(cd target/builds && sha256sum -c herdr-crossroads-0.4.0-x86_64-unknown-linux-gnu.tar.gz.sha256)
tar -tvzf target/builds/herdr-crossroads-0.4.0-x86_64-unknown-linux-gnu.tar.gz
```

This block is the Linux preflight. On each native Mac use the corresponding
[macOS helper/prerequisites](builds.md#macos-020-preparation) instead of the Linux
build/archive commands; also check `tests/test_macos_workflow.py`.

### Linux CI build environment

The public Linux job keeps formatting, Clippy, Rust tests, and the portable
helper checks on the GitHub-hosted Ubuntu runner. The Linux build-helper
suite and the actual release link, four full PTYs, and packaging run in a
container because the runner's installed GCC and glibc inputs can drift.
The [container recipe](../.github/workflows/linux-builder.Dockerfile) uses
the SHA256-pinned official Ubuntu Base 24.04.5 amd64 tarball and APT's signed,
hash-pinned `noble`, `noble-updates` and `noble-security` indexes from the
[2026-12-07 09:00 UTC Ubuntu snapshot](https://snapshot.ubuntu.com/ubuntu/20261207T090000Z/).
Update to a reviewed stable Noble snapshot deliberately; floating latest would
change release inputs without renewing the build and license evidence.
APT plans one transaction from those indexes for the pinned tools, startup
and runtime packages, updates to the installed base, and transitive dependencies.
A [CI helper](../.github/workflows/linux-builder-packages.sh)
fetches its exact payloads in parallel, with bounded retries across the pinned
snapshot, the official Ubuntu archive and security servers, and nearby official
snapshots. These alternatives serve only payloads: they cannot change package
selection.
APT verifies each download against the selected index's SHA256, and the helper
checks the size before staging it under APT's cache filename. Installation
uses the same transaction with downloads and container networking disabled.
If the base, indexes, or any exact payload are unavailable, or installed inputs
no longer match, CI fails rather than using the runner or a different index.

The 2026-12-07 rootless check of the hash-pinned base started with empty package
lists and archives. All three `InRelease` pins passed; all 93 APT payloads came
from the pinned snapshot. With the Git payload removed, the offline install
failed without changing dpkg status. With the complete cache, APT installed
73 packages and upgraded 20 without network access; a simulated upgrade against
the same snapshot found no further upgrades. Compared with the previous builder,
the same 164 packages were installed, with 53 version changes. Bubblewrap's
single mapped UID required using namespace root for APT's acquisition user;
this was not hosted Docker execution and changed no host packages.

**Previous builder (2026-10-15 snapshot):** On 2026-12-04 a local rootless
check of the pinned Ubuntu Base started with empty package lists and archives.
Both `InRelease` pins passed, all 76 planned
payloads were fetched from official endpoints, and APT installed all 76 in an
isolated network namespace. With only the exact Git payload missing, offline
installation failed without changing the dpkg status. The local check used
Bubblewrap with a single mapped UID, not the hosted Docker executor. The previous
[hosted run, attempt 2](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/47127739618/attempts/2)
failed on HTTP 502/503 before this repair; the changed workflow still needs a
fresh hosted run.

The build container reuses the runner's pinned Rust 1.99.0 toolchain read-only
and a copy of the Cargo registry populated by the locked Cargo tests. It checks
the notices against the actual installed inputs before any package work.
Repository source is read-only and the build runs as the runner's unprivileged
user without network access, added capabilities, or credentials. Only the
staged Cargo cache and `target/` are shared writable. The container uses
`umask 022` so the archived binary remains executable for all users. The normal
runner then uses the pinned Herdr to install and test the exact resulting
archive before uploading it, its checksum, and the same link map and provenance
sidecars.

The helper builds the locked optimized explicit-target binary and runs all four
full PTYs (latency, render, keymaps, hints) before packaging. Cargo tests' partial
keymap coverage is not a substitute. Current Agent coverage is included in those
same harnesses; see [the current test contract](keymaps.md#local-verification).
Published 0.3.1 receipts do not accept the later source-only Agent behavior or
its new manifest entrypoints; no version or release approval follows from local
focused checks. Review version agreement, source changes,
gate results, tar membership/mode/ownership, and both checksums before requesting
release approval. A file left by an earlier build is not fresh success evidence.
Run `sha256sum -c herdr-crossroads.sha256` after extraction into a separate empty
directory. Do not run concurrent builds in the same checkout.

The JSON/map sidecars are evidence outside the unchanged four-member tar and are
uploaded with the archive/checksum by CI using explicit versioned filenames.
They bind the final map to the exact tested binary, record tool/link command output,
and preserve installed package/source versions and file hashes where available.
See [builder evidence and limits](builds.md#builderlink-evidence-not-distribution-approval).
Review the normalized raw map rather than treating every traced file or GCC
candidate as an actual contribution. The [active Ubuntu profile](#active-ubuntu-2404-system-profile)
records the current builder inputs. The [historical Ubuntu profile](#ubuntu-2404-system-profile)
records the old PR run's inputs and cannot validate the current builder. The
[0.0.1 CI gate and matching raw-map/ELF checks](builds.md#current-001-public-pipeline-evidence)
passed; repeat these checks for each new asset before distribution. A successful collection,
profile match, or build alone is not distribution approval.

## License inventory and verification

`THIRD-PARTY-NOTICES.md` preserves actual full license/copyright/attribution
texts, not just SPDX expressions, including system startup/runtime package records
and the full system license files those records reference.
`scripts/third-party-notices.py --write` uses offline, locked Cargo trees
(`-e normal,build`) and metadata for `x86_64-unknown-linux-gnu` and
`x86_64-pc-windows-gnu`. The current source union inventory
covers **84 unique active registry package versions**, including both `syn`
and `hashbrown` versions. Each package records exact name/version, crates.io
provenance, Cargo.lock checksum, upstream license expression, and all packaged
license, NOTICE, copyright and attribution files found by name recursively.
The GNU import crate's omitted license texts use hash-pinned, byte-identical
upstream workspace licenses from cached `winapi 0.3.9`; the binary import archive
whose name contains `license` is not decoded as a text notice. MinGW-w64 v13
runtime and winpthreads notices are included in full; GCC GPLv3/Exception 3.1
texts remain in the system inventory. Native input/member proof is still required.
No packages are downloaded. The conservative whole normal/build graph includes
build-only/proc-macro dependencies; it is not a claim that every entry is linked.
Dev-only and inactive-target dependencies are excluded.
The retained Linux-only `generate_html(windows=False)` path renders the input
checkout's Linux graph; it is not the current default generation scope.

The exact cached manifests identify `jsonc-parser 0.34.0` and `ratatui 0.30.2` as
MIT, `serde_json 1.0.151` as MIT OR Apache-2.0, and
`unicode-general-category 1.1.0` as Apache-2.0. `foldhash 0.2.0` has Zlib terms;
`unicode-ident 1.0.26` additionally requires Unicode-3.0. The current source graph
adds `unicode-normalization 0.1.25` (MIT OR Apache-2.0) and its dependency
`tinyvec 1.13.3` (Zlib OR Apache-2.0 OR MIT) on both targets. Their actual upstream
texts, including copyright notices, are preserved. No single license selection
is inferred from a multi-license expression.

Rust's standard library is outside Cargo.lock. The notice also reproduces the
installed **Rust 1.99.0**, commit
`b940084d7eb6a299eb4bfeb8e34901bc051e7ac4`,
`share/doc/rust/COPYRIGHT-library.html` in full, recording its SHA256. This upstream
inventory includes 141 out-of-tree package entries and cross-target/build material;
it is deliberately conservative, not a Linux link map.
Rust's exact-commit [COPYRIGHT](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/COPYRIGHT)
identifies this file as the standard-library attribution source. The public
versioned documentation URL returned 404 on 2026-10-15, so the installed
toolchain's notice file was used with explicit read authorization.

The generator renders its reviewed HTML vocabulary into Markdown headings,
links, nested blockquotes (preserving the scope of Rust's in-tree exceptions),
and expanded notice sections rather than embedding the upstream HTML body.
Preformatted license text is HTML-decoded exactly once and fenced without
stripping or reflowing it; fences exceed any backtick run in the text. Cached
crate files are read as UTF-8 bytes, preserving their original CRLF where present
(the old HTML generator normalized those line endings). `.gitattributes` disables
Git text normalization for this generated file so checkouts retain those bytes
and the installer compatibility pin. Targeted `-text` rules also preserve
`LICENSES/*-system.json` and `LICENSES/glibc-*-startup.txt`: their exact bytes are
part of the checked notice provenance, including on `core.autocrlf=true` Windows
checkouts. Tests materialize a real Git index with that conversion enabled and
verify both preserved evidence and rejection/detection of changed evidence.
The upstream Rust HTML
SHA256 still identifies the original source bytes, not the Markdown rendition.
For the current Linux graph, tests compare all 464 preformatted blocks in order,
all prose and external links, and all 146 active packaged license/notice files
against the exact local sources. Separate installer tests use the frozen
historical Cargo manifest and lockfile, not the current graph, to reproduce the
pinned compatibility notices. With its original newline normalization, the
historical HTML reproduces the hash from reviewed source
[`490b0d74dc866b6ed83786f7aaa5657c35db5c51`](https://github.com/eisenhauer-dev/herdr-crossroads/blob/490b0d74dc866b6ed83786f7aaa5657c35db5c51/THIRD-PARTY-NOTICES.html).
On 2026-10-16, the public `v0.1.0` archive and its adjacent checksum were read
and verified: archive SHA256
`d55b5bc611f74a7f1a61de789428e01fcf9b414640153c796f10a6a8a049304e`,
with the exact pinned HTML and checkout-matching `LICENSE`. This read-only check
does not replace a new native installation or distribution acceptance run.

For approved dependency/toolchain/builder changes, with exact cached crate sources,
the installed toolchain's Rust documentation, native GCC driver, `dpkg-query`,
and installed package copyright/common-license files matching one reviewed profile:

```sh
python3 scripts/third-party-notices.py --write
python3 scripts/third-party-notices.py --check
python3 tests/test_notices.py
```

Review the inventory and full-text diff; generation is not legal approval.
`--check` is the pre-build gate: it compares a deterministic parsed Cargo
manifest/lock fingerprint (excluding only this project's version), exact Rust
version, and actual installed system inputs against either reviewed builder.
Matching includes resolved GCC candidate paths/hashes, exact binary/source package
versions and complete installed copyright/common-license bytes. Both active
profiles and their exact source evidence are mandatory; notice-text hashes and
source-evidence hashes are checked, and the canonical system section must equal
its checked-in-data rendering. Missing, changed or unreviewed inputs fail before
Cargo/PTYs; `--write` also refuses an unreviewed host rather than silently capturing
it. The two profiles are explicit, not a generic builder/plugin mechanism.

Generation renders both conservative labeled profiles in stable order, producing
the same canonical notice on either builder. It does not overwrite the reviewed
records from the current host. `test_notices.py` reproduces the entire notice from
cached crates, installed Rust notices and reviewed system data, and tests both
profile matches plus drift/missing/tampered evidence. Full regeneration requires
the installed Rust documentation; the CI build's mandatory `--check` does not.
Neither command downloads dependencies or proves attribution completeness or
newly linked ELF contributions. These are builder controls, not runtime distro
constraints. Reassess changed builders, custom license paths and inline attribution
requirements explicitly rather than assuming filename matching covers future inputs.

### Active Ubuntu 24.04 system profile

[`LICENSES/ubuntu-24.04-20261207-system.json`](../LICENSES/ubuntu-24.04-20261207-system.json)
records the installed startup/runtime inputs from the dated snapshot, not an
artifact from hosted CI. The three snapshot `InRelease` files matched the signed
metadata served by the live archive and security endpoints on 2026-12-07,
verified with Ubuntu archive key `F6ECB3762474EDA9D21B7022871920D1991BC93C`
from the pinned base. The profile's seven exact `.deb` payloads matched the
signed `noble-updates` amd64 package index. The 13 recorded candidates, `crt1.o`,
and all 11 installed copyright/common-license files matched the extracted payloads.

| Inputs | Binary/source package version |
| --- | --- |
| glibc startup, nonshared and runtime inputs | `libc6-dev:amd64`, `libc6:amd64`; `glibc 2.39-0ubuntu8.12` |
| GCC CRT and static runtime | `libgcc-13-dev:amd64`; `gcc-13 13.3.0-6ubuntu2~24.04.1` |
| Dynamic GCC runtime | `libgcc-s1:amd64`; `gcc-14 14.2.0-4ubuntu2~24.04.1` |

The [exact glibc evidence](../LICENSES/glibc-2.39-0ubuntu8.12-startup.txt)
records the chain from the signed `noble-updates` `InRelease` through `Sources.xz`
to the DSC and source archives, with the full eight exception headers from the
patched files. The archive and DSC bytes are authenticated by the signed Ubuntu
index; the DSC uploader and upstream signatures were not independently verified.
The exceptions apply only to those files, not `csu/init.c` or
`csu/static-reloc.c`. No prior binary, notice payload or published asset was changed.

The refreshed builder's pre-bump local link matched the authenticated startup
objects. Its bound ELF and map showed the expected glibc and GCC startup
sections, no `libc_nonshared.a` or static `libgcc` contributions, and neither
`_IO_stdin_used` nor `_dl_relocate_static_pie`. The ELF used external `libc`,
`libm`, `libgcc_s` and the glibc loader. All four full PTY gates passed; the
local archive matched both checksums, the tested binary, and the canonical
notice bytes. Isolated Herdr 0.9.5 install/reinstall, rejection checks, and
all four installed-binary PTYs also passed for that archive. These are local
results for one link; repeat the comparison on the final CI artifact before
distribution.

### Ubuntu 24.04 system profile

**Historical evidence, not accepted for new builds.**

`LICENSES/ubuntu-24.04-system.json` records actual candidates from public PR run
[38812409902](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/38812409902),
commit `47b5a5774eb6227809c222323668a6c1e5b35b2f`, artifact `12008823316`.
Its binary SHA256 is `63857e066f8e4c7821114107292e5e973aaab0b12144ab13b1a63e59611bace1`;
its normalized map SHA256 is `ef6bbe624753a8a54c94a0592f155c90fecfa0fdf5f66ebbd3271ccb5c3432b6`.
All 14 collected GCC candidates, including `crt1.o`, matched bytes extracted from
the exact official Ubuntu `.deb` packages. The canonical profile uses the same 13
startup/runtime queries as the local notice inventory (excluding `crt1.o`).

| Inputs | Binary/source package version |
| --- | --- |
| glibc startup/nonshared/development inputs and runtime/loader | `libc6-dev:amd64`, `libc6:amd64`; `glibc 2.39-0ubuntu8.9` |
| GCC CRT/static runtime/development linker inputs | `libgcc-13-dev:amd64`; `gcc-13 13.3.0-6ubuntu2~24.04.1` |
| Dynamic GCC runtime | `libgcc-s1:amd64`; `gcc-14 14.2.0-4ubuntu2~24.04.1` |

Exact package archive paths, sizes and SHA256 values are preserved in the profile;
downloads used `https://archive.ubuntu.com/ubuntu/` plus those paths. On
2026-10-15 all seven downloaded packages (including matching `gcc-13-base`,
`gcc-14-base` copyright providers and `base-files`) matched Ubuntu's official
`noble-updates/main/binary-amd64/Packages.xz`. That index matched its `InRelease`
hash; `gpgv` verified the latter with Ubuntu archive key
`F6ECB3762474EDA9D21B7022871920D1991BC93C` from the installed archive keyring.
The profile preserves all exact package copyright texts and referenced full common
licenses. Common-license donor `base-files 13ubuntu10.5` is **not** claimed to be
the runner's installed version: the gate checks those license bytes, not the donor
package version. None of these packages was installed for this verification.

For the later source notice refresh, the exact packages were retrieved from the
[official Ubuntu snapshot at 2026-10-15 00:00 UTC](https://snapshot.ubuntu.com/ubuntu/20261015T000000Z/).
Their sizes and SHA256 values matched both its signed `noble-updates` package
index and the existing profile. They were used in an isolated Ubuntu 24.04
builder without changing host packages or the reviewed profile. The unchanged
generator matched all 13 candidates and 11 notice/license files before
regenerating. This does not change any published tag, archive, or installer pin.

[Exact Ubuntu glibc source evidence](../LICENSES/glibc-2.39-0ubuntu8.9-startup.txt)
records the DSC and both archive URLs/sizes/hashes, complete patched-file hashes
and all eight full exception headers. Archive sizes/hashes matched the exact
`glibc_2.39-0ubuntu8.9.dsc`; `dpkg-source --no-check -x` successfully applied the
entire Ubuntu patch series before the headers were extracted. The DSC signature
was not verified: HTTPS primary-source retrieval and matching DSC checksums are
the stated source-provenance boundary, distinct from signed binary-index checking.
As for the local profile, `csu/init.c` and `csu/static-reloc.c` have no such exception.
Do not extend the eight file-specific exceptions to those or other sources.

On 2026-10-16 the bound map and exact downloaded ELF from this run were checked
against the verified package objects and patched source. The map contains
`Scrt1.o` ABI-note, unwind and `_start` sections, `crti.o`/`crtn.o` init/fini
sections, and GCC CRT contributions; no static `libc_nonshared.a`, `libgcc.a` or
`libgcc_eh.a` contributions appear. The ELF and map lack `_IO_stdin_used`
(`csu/init.c` data) and `_dl_relocate_static_pie`. The patched `csu/Makefile`
identifies `Scrt1.o` inputs as `start.os`, `abi-note.o` and `init.o`; the unused
`init.c` data is discarded. This checks that run's actual startup contributions,
not arbitrary later builds or a universal glibc exception.

The retained local copy of the old PR artifact carries the old local-only notices; it is evidence for
its candidate bytes, not a corrected distribution asset. The fresh
[0.0.1 pipeline verification](builds.md#current-001-public-pipeline-evidence)
passed the new mandatory matching-profile gate, all four full PTYs and
packaging/upload, independent four-member tar/checksum/canonical-notice checks,
and matching raw-map/ELF reconciliation before the 0.0.1 publication;
these artifact-specific checks must be repeated for new assets.

### Installed system provenance and verified startup exceptions

Read-only local investigation on 2026-10-15 established these exact installed
binary/source package versions through `gcc -print-file-name`, resolved paths,
`dpkg-query -S`, and `dpkg-query -W`:

| Inputs | Binary package | Source package/version |
| --- | --- | --- |
| `Scrt1.o`, `crti.o`, `crtn.o`, `libc.so` linker script, `libc_nonshared.a` | `libc6-dev:amd64` | `glibc 2.43-2ubuntu2.4` |
| GCC CRT objects, `libgcc.a`, `libgcc_eh.a`, `libgcc_s.so` linker input | `libgcc-15-dev:amd64` | `gcc-15 15.2.0-16ubuntu1` |
| `libc.so.6`, `ld-linux-x86-64.so.2` | `libc6:amd64` | `glibc 2.43-2ubuntu2.4` |
| Dynamic `libgcc_s.so.1` | `libgcc-s1:amd64` | `gcc-16 16-20260322-1ubuntu1` |

The binary package versions equal their source versions above. In particular,
the dynamic GCC runtime is **not** version 15.2.0 merely because the compiler is.
The artifact records resolved paths and SHA256 for all candidate inputs, full
copyright records from `/usr/share/doc/{libc6,libc6-dev,gcc-15-base,gcc-16-base}/copyright`,
their provider package versions, and full referenced `/usr/share/common-licenses/`
texts, including LGPL-2.1 and GPL-3. The common-license provider is
`base-files 14ubuntu6.2`; GCC notice providers match their respective GCC source
versions. Package-wide records also describe unrelated languages/architectures;
they are preserved conservatively, not asserted to be linked.

GCC's installed record explicitly assigns libgcc and `crtstuff.c` (the source
named in `crtbeginS.o`/`crtendS.o`) GPL-3-or-later with Runtime Library Exception
3.1. Its full exception is delivered. Section 1 permits eligible independently
compiled combinations under their own terms; this does not waive requirements
for arbitrary GPL code. The documented Rust/LLVM compilation and native GCC
linking route fits its eligible-process definition when no proprietary GCC
intermediate-representation optimizer is used; reassess a changed compilation route.

The ELF is PIE; its comments identify Rust 1.99.0, Ubuntu GCC
15.2.0-16ubuntu1, and LLD 23.1.1. On 2026-10-15 a fresh link produced
`target/builds/herdr-crossroads-link.map`, SHA256
`b357010a49224ddc4e09a1510c814775f9b7f6677ffbf8a8ef87ea241b8d6052`.
The mapped executable is byte-identical to the release-gate executable, SHA256
`146d556e5afee59c61b0664b85457b16b31764d0662062ce553edc4374248c1c`.
The map records contributions from `Scrt1.o`, `crti.o`, `crtn.o`,
`crtbeginS.o` and `crtendS.o`; no `libc_nonshared.a` member contributes.
This is fresh local link evidence, not a recovered historical map or a result
for another builder. The diagnostic command was:

```sh
cargo rustc --offline --locked --release --bin herdr-crossroads \
  --target x86_64-unknown-linux-gnu -- \
  -C "link-arg=-Wl,-Map=$PWD/target/builds/herdr-crossroads-link.map"
```

The ELF dynamically needs `libc.so.6`, `libgcc_s.so.1`, and the loader, with no
RPATH/RUNPATH. These shared libraries are not bundled; no source offer is being
made for copies this asset does not distribute. That fact does **not** exempt
startup/static code incorporated into the executable.

The earlier unavailable-header blocker is resolved by exact Ubuntu primary-source
evidence. [The checked-in startup notice data](../LICENSES/glibc-2.43-2ubuntu2.4-startup.txt)
preserves all eight full copyright/license/exception headers, complete-source
SHA256 values, archive URLs/sizes/hashes, and the patch-review method. The source
archives came from `https://archive.ubuntu.com/ubuntu/pool/main/g/glibc/`:

- `glibc_2.43.orig.tar.xz`: 20,297,012 bytes, SHA256
  `d9c86c6b5dbddb43a3e08270c5844fc5177d19442cf5b8df4be7c07cd5fa3831`.
- `glibc_2.43-2ubuntu2.4.debian.tar.xz`: 530,764 bytes, SHA256
  `28103a7cf808c29901c6053d89a4e8299880abfbb850c0d97a09c8df8533e306`.

Both archive sizes/hashes were independently checked against the exact
`glibc_2.43-2ubuntu2.4.dsc`; selected extracted files matched their original
archive members byte-for-byte. All **103 active patches** in the exact Debian
series were inspected through their unified/git diff path headers: none changes
the eight selected sources or `csu/init.c`/`csu/static-reloc.c`. Therefore this
series does not remove the selected exceptions. This was a source/path review,
not a glibc rebuild or an executed full patch application.

The full headers of `sysdeps/x86_64/{start,crti,crtn}.S`, `csu/abi-note.c`,
`stdlib/{atexit,at_quick_exit}.c`, `sysdeps/pthread/pthread_atfork.c`, and
`debug/stack_chk_fail_local.c` explicitly give unlimited permission to link their
compiled versions with other programs and distribute those programs without
restriction coming from use of those files. The latter four cover every member
of the installed `libc_nonshared.a`. The generator embeds the checked-in data
verbatim (HTML-escaped), checks its source-package/version against installed
`Scrt1.o` ownership metadata, and requires no temporary source directory or
network access. No source/relinking offer is needed for combinations covered by
these file-specific exceptions; they do not exempt arbitrary glibc code.

**Local startup-source gate passed:** the matching map contains only the covered
`Scrt1.o` start/unwind and ABI-note sections, plus the covered init/fini sections
from `crti.o`/`crtn.o`. Neither the map nor the final ELF symbol table contains
`_IO_stdin_used` or `_dl_relocate_static_pie`; their uncovered source units
`csu/init.c` and `csu/static-reloc.c` do not contribute code/data to this artifact.
The GCC CRT contributions are covered by the documented Runtime Library
Exception. Retain and repeat this final binary/map comparison on the actual
packaging builder; notice-generator tests alone do not establish it. Repack and
reverify the four-member archive whenever notices change, and reassess if
libraries are bundled, source versions change, or linking changes. No universal
clearance or other-platform execution result is established by this evidence.

The earlier local-only-notice four-member asset was rebuilt and verified on
2026-10-15, with all
four full PTYs and matching final binary/map evidence. Both isolated real-Herdr
0.9.5 harnesses passed; [current native evidence and hashes](installation.md#native-distribution-acceptance)
are distinct from the retained historical two-member evidence. This remains
local preparation, not publication or final release approval. Those native results
precede dual-profile notice regeneration. The
[subsequent local native acceptance](installation.md#dual-profile-local-acceptance)
passed against the repackaged dual-profile asset. Public acceptance was still
pending at that historical checkpoint; the later real cycle is recorded above.

## Public CI and later publication remain separate

The **Linux · Build & Tests (x86_64)** job accepts `push`, `pull_request`, and manual
`workflow_dispatch` on an existing ref. Every invocation remains public-only,
read-only, and uses the same gates and helper. Only successful packaging writes
the exact versioned name to step outputs; upload selects its tar, archive
checksum, provenance JSON and link map, never a `target/builds/` wildcard. There is no tag trigger or release
publication job.

The helper-test step includes `python3 tests/test_pr_source_policy.py`,
`python3 tests/test_version.py`,
`python3 tests/test_build_provenance.py`,
`python3 tests/test_install_binary.py`, and
`python3 tests/test_distribution_helpers.py`,
also present in the local preflight list above. The packaging step runs
`python3 tests/test_build_linux.py` inside the reviewed Ubuntu container, after
the notice check and before `sh scripts/build-linux.sh`. Full notice reproduction is an
additional local-builder check, not an existing CI helper step. Installer unit tests use synthetic assets
and isolated destinations, not a live installation or real Herdr integration.
Distribution helper tests validate fixture preparation and current PTY cells
without launching Herdr; the historical live-server opt-in harness remains outside CI.
The new `tests/test_release_install_helpers.py` checks isolated fixture helpers;
CI additionally runs `tests/test_release_install.py` with pinned Herdr 0.9.5 and
the exact packaged archive before upload. This actual managed install/reinstall,
negative/config-retention and installed-binary four-PTY gate uses local Git/assets
and no server/popup. Its native execution passed on all three targets in the
[current candidate runs](builds.md#current-020-three-platform-ci-evidence), separately
from the historical public runs below. The macOS workflow runs its four full PTY
gates on the fresh final-linked binary inside packaging, each with a five-minute
watchdog, rather than also testing a separate ordinary release build. Real
installation acceptance still precedes exact-asset upload. Both workflows remain
public-only/read-only with manual publication separate.

The public [main run on 2026-10-15](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/38775076190)
passed the gates, explicit-target build, all four full isolated PTYs, packaging,
and upload on Ubuntu 24.04. This is not a dry-run release publication.
Independent [downloaded pipeline-artifact verification](builds.md#downloaded-public-pipeline-verification)
passed on 2026-10-15, including all four full local PTYs against the downloaded
binary. The later [0.0.1 public pipeline](builds.md#current-001-public-pipeline-evidence)
passed the new Ubuntu builder gate and matching system/link provenance checks.
The [release-procedure local trial](installation.md#pipeline-asset-local-trial)
passed using that public CI artifact, not a released asset or public download-mode
installation. The later publications of both test prereleases and the completed
real public cycle are recorded above. Before any new tag, push, or publication, obtain
explicit approval for that action and the reviewed version/ref/assets. A proposed
tag convention is `v<version>` (for example `v0.0.2`); no tag is created here.

Local Linux x86_64 evidence uses glibc 2.43. The public CI run separately verifies
its Ubuntu 24.04 isolated test environment, not live Herdr integration there,
a minimum glibc version, or another distribution. The separate
[native Herdr 0.9.3 local managed lifecycle test](installation.md#native-distribution-acceptance)
passed on 2026-10-14, including replacement and return with a test-only version
fixture. The earlier local-only-notice four-member asset passed both 0.9.5 native harnesses on
2026-10-15, including notice retention and version-specific registration/uninstall
checks. Neither run proves new-runtime upgrade compatibility or the separate
Herdr update command. The separate pinned public 0.0.1 tests passed as recorded above;
the later full public cycle passed separately. Those historical tests did not
authorize the regular release; its separate approval and publication are recorded
at the start of this guide. No GitHub release automation is implemented.
The opt-in real-Herdr sandbox test is main-owned, not a routine release command.
The public source is `eisenhauer-dev/herdr-crossroads`; public repository
access was verified on 2026-10-15. Public CI execution and upload are verified;
0.0.2 tag/assets and the actual public cycle were subsequently verified as recorded
above. Neither the verified test cycle nor the pipeline-asset local trial constitutes
regular-release approval.
Downloaded pipeline-artifact verification is
recorded in the build guide; it is not a released-asset installation test.
