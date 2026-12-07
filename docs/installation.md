# Binary installation

Released **0.3.1** is the regular
[Latest release](https://github.com/eisenhauer-dev/herdr-crossroads/releases/tag/v0.3.1)
(2026-11-10), with assets for Linux x86_64 glibc, Apple Silicon/Intel
**macOS 15.0+**, and Windows x86_64 GNU. The local package/manifest version is
**0.4.0**, not yet published. The 0.3.1 release includes the native setup
dispatcher; **0.3.0 binaries remain immutable** and
cannot run that dispatcher. The default-branch source additionally contains the
post-tag Windows ACL append fix from [PR #20](https://github.com/eisenhauer-dev/herdr-crossroads/pull/20).
An existing 0.3.1 binary needs only the updated actual plugin checkout's helper
scripts for that fix, not a rebuild; `--ref v0.3.1` retains the pre-fix scripts.
Windows 10/11 certification is not established by the release or fix.
The published `--ref v0.2.0` Linux/macOS fallback retains its original behavior.
Published **0.1.0 remains
Linux-only and immutable**. Historical 0.2.0 native packaging and isolated real-Herdr
installation CI passed on all three Linux/macOS targets. Separate
[0.3.0 candidate receipts](releases.md#fresh-030-ci-preparation) record later native
gates; they are not public-install proof or final-tree release approval.

Crossroads `0.1.0` is the first regular Linux release, for
`x86_64-unknown-linux-gnu` only, published as
the then-[Latest release](https://github.com/eisenhauer-dev/herdr-crossroads/releases/tag/v0.1.0)
on 2026-10-16 with exactly four reviewed clean CI assets, not a prerelease.
Its [public installation checks](#regular-010-public-installation) passed on Herdr 0.9.5.

The local binary with personal build paths was not published; see
[CI artifact evidence](builds.md#regular-010-public-pipeline-evidence).
Historical `0.1.0` artifacts below were not renamed or reused.
`0.0.2` remains the latest published test version.
The version-pinned binary installer uses a manifest `[[build]]` hook:
`command = ["python3", "scripts/install-binary.py"]`. It installs the agreed
version into the manifest's fixed `target/release/herdr-crossroads` path. It does
not build, execute the binary, or register/activate a plugin. By default it
downloads the exact archive and checksum from the fixed GitHub Release route
`https://github.com/eisenhauer-dev/herdr-crossroads/releases/download/v<VERSION>/`.
An explicit `CROSSROADS_ASSET_DIR` selects offline local assets instead.
Both test versions are retained non-latest prereleases, each with exactly four
reviewed CI assets. The
[v0.0.1 prerelease](https://github.com/eisenhauer-dev/herdr-crossroads/releases/tag/v0.0.1)
is published from reviewed source `1610de9c969a487bb639881cd0c71fe1ee0e3ee2`,
with the exact four reviewed pipeline assets. Its isolated Herdr 0.9.5 public
CLI-install and pinned native single-version tests passed on 2026-10-16, including
opening, search, stable-ID focus, reopening/closing, notices, uninstall and owned
shutdown. All four public downloads matched the approved hashes, and
[main CI run 38871442877](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/38871442877)
passed. The local receipt is `target/public-cycle/0.0.1-verification.json`.
The [v0.0.2 prerelease](https://github.com/eisenhauer-dev/herdr-crossroads/releases/tag/v0.0.2)
points to reviewed source `c24df0876dae2a219bb833695829f7dc99433ae2` and uses only
the [verified clean CI assets](builds.md#current-002-public-pipeline-evidence), not
the local binary with personal build paths. The real public
0.0.1 → 0.0.2 → 0.0.1 cycle passed on 2026-10-16, as detailed below. This verified
test cycle is not approval for a regular 0.1.0 release.
There is no short-name registry.

## Windows preparation limitations

The released 0.3.1 dispatcher and current helper support Windows. The manifest uses
`python scripts/install-binary.py` on Windows (not `python3`) and a separate
`crossroads-windows` pane pointing to `./target/release/herdr-crossroads.exe`.
The `crossroads` pane remains **Linux/macOS-only**. The updated `setup-keybind`
action supports all three platforms and selects `crossroads-windows` on Windows;
use the released 0.3.1 binary or a current source build, with its matching manifest
and helper. The Agent entry requires the source build. For the post-tag
ACL fix, update the scripts in the checkout Herdr actually uses (or the linked
source checkout), not an unrelated clone; no new 0.3.1 binary is needed. A pinned
`v0.3.1` checkout does not contain that later fix. Do not copy the Unix
quickstart's manual launch entry unchanged on Windows.
The source-declared Windows launch command is:

```powershell
herdr plugin pane open --plugin herdr-crossroads --entrypoint crossroads-windows
```

On 2026-10-28 the user reported successful basic source-build/link/live-popup use
on a physical Windows 11 PC ("latest version", exact build unrecorded), using
Herdr 0.9.5 and local `develop` head `6c464a799e826d246e83357c01ab4298f406c79d`.
The initial `platform_unsupported` error came from opening the Unix `crossroads`
entrypoint; the user confirmed success after switching to `crossroads-windows`.
This is user-reported manual evidence, not an automated hardware test, a recorded
per-function checklist, Windows 10 coverage or managed-install acceptance.
On 2026-11-04 the user accepted the existing Windows tests as sufficient and waived
additional Windows 10/11 managed-install/live-popup testing. This records acceptance
of the testing scope, not execution of those tests or Windows 10 certification;
native GNU preparation subsequently passed on Windows Server 2025 at the `b5a86ed`
source tree, including packaging, exact installed-byte checks and fake-host ConPTY
acceptance, not real-Herdr integration. See the [first GNU success receipt](builds.md#first-successful-gnu-preparation).
The earlier prior-notice preparation assets are not rewritten by subsequent
releases. Private UCRT Windows 10/11 compatibility is not established; historical
provenance flags and licensing/source-attribution limits remain as recorded.
Source preparation needs Git, Python 3.11+, Rust `1.99.0-x86_64-pc-windows-gnu`
and the [approved MinGW-w64 builder](builds.md#windows-gnu-toolchain-and-attribution);
historical MSVC success does not validate the GNU migration. This does not
certify Windows 10/11. Native CI passed for the post-tag helper change; on
2026-11-10 the user also reported successful setup and `prefix+f` popup launch
after choosing **Reload config** in Herdr's menu. The action log showed
`status = "succeeded"`, exit 0, empty stderr and `Added prefix+f` at the expected
`AppData/Roaming/herdr/config.toml` path. The exact Windows version/build was not
recorded. This bounded source-checkout report is not managed-install acceptance,
an all-functions test or Windows-version certification. See the
[post-tag checkpoint](releases.md#post-tag-windows-helper-checkpoint).

The installer selects `x86_64-pc-windows-gnu` for an AMD64/x86_64 host reporting
Windows version 10 or newer; old/unknown versions and other architectures fail.
It expects the checkout version's `.tar.gz` plus checksum. For local `0.4.0`
preparation this is `herdr-crossroads-0.4.0-x86_64-pc-windows-gnu.tar.gz[.sha256]`,
with exactly
`herdr-crossroads.exe`, `herdr-crossroads.exe.sha256`, `LICENSE`, and
`THIRD-PARTY-NOTICES.md`. Common checksum/notice/member checks precede native
writes; the binary must pass AMD64 PE32+ console-executable header checks, not
be a DLL. Header checks do not prove execution or OS compatibility.

Windows installation uses `scripts/windows-files.py`, not Unix directory-FD or
mode semantics: it requires a local absolute drive path, pins directory ancestors
against rename, rejects reparse-point ancestors/destinations, and stages/syncs
individual replacements in `target/release/`. This is not a three-file transaction.
The pin requests `FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES` and shares read/write
but not delete access; installation fails closed if those directory permissions or
sharing requirements cannot be met. Attribute-only handles did not block rename
in native run `39617733551`; the corrected access mask and all ten distribution
checks passed in [run 39619790130](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/39619790130),
including pinned-parent rename, junction swap and existing DELETE-handle rejection.
See Microsoft's
[CreateFileW sharing rules](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)
(updated 2025-07-01) and
[directory access rights](https://learn.microsoft.com/en-us/windows/win32/fileio/file-access-rights-constants)
(updated 2021-01-07), checked 2026-10-21.
Close the popup before replacing the executable: Windows can reject replacement
of a running binary. Nothing here proves an actual Herdr managed installation.
See [preparation evidence and remaining gates](builds.md#windows-preparation-not-certification).

Release notices are checked byte-for-byte against the trusted checkout.
`.gitattributes` pins `LICENSE` to LF for both `core.autocrlf=true` and `false`;
vendor notices retain their deliberate `-text` policy. Historical Windows
preparation archives with CRLF `LICENSE` are rejected against this canonical
checkout and require fresh packages, not installer normalization or edited
archives. Existing clones with a stale CRLF `LICENSE` must refresh that file from
the matching source after preserving any local edits.

Setup below covers Linux/macOS/Windows with platform-specific filesystem safeguards;
dated installation receipts retain their original platform/version scope.

## Source-only Agent starts

The current source manifest provides both Select and Agent entrypoints. Rebuild
with `cargo build --release --locked` in a trusted source checkout and use the
matching manifest; published 0.3.1 binaries do **not** implement `--agent`.
The existing version-pinned installer downloads published bytes, not this new
source behavior. Updating only helper scripts is insufficient for Agent.

From a shell inside your running Herdr session, after linking the trusted checkout:

```sh
# Linux/macOS
herdr plugin pane open --plugin herdr-crossroads --entrypoint crossroads-agent
```

```powershell
# Windows
herdr plugin pane open --plugin herdr-crossroads --entrypoint crossroads-agent-windows
```

The corresponding binary commands are `./target/release/herdr-crossroads --agent`
on Linux/macOS and `.\target\release\herdr-crossroads.exe --agent` on Windows;
they require the same Herdr CLI/socket environment as ordinary startup. Omitting
`--agent` opens Panes. Do not combine it with `--setup-keybind`: that fails
before either setup or runtime. All four manifest panes retain 90%×90% sizing.
These commands are source-checked examples, not a new native-platform, true
installation, or live-Herdr acceptance receipt.

## Keyboard launch setup

Install with `herdr plugin install eisenhauer-dev/herdr-crossroads`, then explicitly
authorize host-config setup with:

```sh
herdr plugin action invoke herdr-crossroads.setup-keybind
herdr plugin log list --plugin herdr-crossroads
```

The single global `setup-keybind` action runs
`./target/release/herdr-crossroads --setup-keybind` from the plugin root on all
three platforms. The native dispatcher runs `python3 scripts/setup-keybind.py` on
Linux/macOS and `python scripts/setup-keybind.py` on Windows, without a shell,
before any UI, host CLI/IPC, status subscription or plugin configuration load.
It inherits helper input/output/environment and propagates its exit status.
Python **3.11+** must still be available on the server's `PATH`; no `python3`
alias is required on Windows. Rust `Command` permits omitting `.exe` here;
Herdr v0.9.5 resolves this relative program against the plugin root.
Installation/build hooks, startup and opening Crossroads never run this helper;
only explicit invocation opts into the host-config write. Dispatch works with the
released 0.3.1 binary or a rebuilt source binary and its matching manifest and
helper. Use the source build for the Agent entry. Published 0.3.0 binaries do
not implement `--setup-keybind`: upgrade that binary (or rebuild from current
source) before using the action. Published 0.3.1 binaries already dispatch the
helper at runtime. To gain the later Windows ACL append fix, update the actual
plugin checkout's scripts, including `scripts/windows-files.py`; do not rebuild
or replace an existing 0.3.1 binary just for this Python-only fix.
Current source setup appends `prefix+f` for Select (`crossroads` on Unix,
`crossroads-windows` on Windows) and `prefix+a` for Agent (`crossroads-agent` or
`crossroads-agent-windows`). The Agent entry requires a rebuilt source binary and
updated manifest; published 0.3.1 binaries lack `--agent`. This is distinct from
the Python-only Windows ACL fix described above.

**Wait for completion before reloading.** A successful invoke response means the
action started, not that setup succeeded. Repeat the log command and match the
invocation's `log_id`; require `status = "succeeded"`, `exit_code = 0`, and stdout
confirming the added/already-configured bindings and target path. On `failed`, read
stderr/error and resolve the problem instead. Only after success choose
**Reload config** in Herdr's menu. In Herdr v0.9.5 this menu
action reloads both server and client configuration; `herdr server reload-config`
alone reloads only the server and can leave the client's keymap stale. If using
that CLI route, restart the client as well.

Then press `Ctrl+b`, followed by `f` for Select or `a` for Agent (or your configured prefix). There is no
automatic reload or launch, avoiding a race with asynchronous setup.
These host launch shortcuts live in Herdr's `config.toml`, not plugin-owned
`keymaps.jsonc`. Inside the popup, `select.open_agent` and `agent.open_select`
default to `a` and `s`; remapping them does not change host launch bindings.

The helper selects the config using the **action process's inherited environment**
(normally the server's), not necessarily the invoking shell's latest environment:

1. Present `HERDR_CONFIG_PATH` selects that exact file.
2. Otherwise present `XDG_CONFIG_HOME` selects `$XDG_CONFIG_HOME/herdr/config.toml`.
3. On Windows, otherwise present `APPDATA` selects `$APPDATA/herdr/config.toml`.
4. On Windows, otherwise present `USERPROFILE` selects
   `$USERPROFILE/AppData/Roaming/herdr/config.toml`.
5. Otherwise `HOME` selects `$HOME/.config/herdr/config.toml` (Linux default).
6. Only on Windows, if none is present, the system temporary directory selects
   `herdr/config.toml` via `GetTempPath2W`/`GetTempPathW`, matching Herdr v0.9.5's
   Rust final fallback rather than Python's different temporary-directory search.
   Verify this reported path especially carefully; it may not be your intended
   persistent config.

Presence, not truthiness, determines precedence. Unlike Herdr's permissive path
resolution, setup rejects empty, relative, or `..`-containing selected paths and
missing `HOME` on Unix, rather than guessing or falling back. An explicit
config path must name a file, not end with `/` (or `\` on Windows). Windows selection
recognizes absolute drive/UNC paths, but writes deliberately require a local
absolute drive path on an ACL-capable filesystem, refusing network/device paths.
Verify the reported path matches your running host's config before reload.

Setup validates existing/proposed TOML with stdlib `tomllib` and appends only the
[README's shell-binding entry](../README.md#add-the-launch-binding-reload-and-open),
with the platform-specific entrypoint above.
Layouts that cannot accept an appended `[[keys.command]]` (such as an inline
`command = []` array) fail without rewriting; use manual setup for those layouts.
Existing bytes/comments (including CRLF) are preserved. On **Linux/macOS**, file
permissions are preserved; new config files are
mode 0600 and missing parent directories 0700. Relative or absolute symlinks,
including chains and symlinked config directories, are followed without replacing
the links: only the final resolved regular file is updated. Relative link targets
may contain `..`; the selected environment path restrictions above are unchanged.
Output reports both the selected config path and resolved target when they differ,
so check which dotfiles file will be edited. Dangling links, loops and nonregular
targets (including directories and FIFOs) are refused without creating missing
link targets. An ordinary missing config can still be created.
Staging uses an exclusive temporary file in the resolved target parent, anchored
by no-follow directory descriptors, flushed/synced and atomically replaced only
after rechecking original metadata/bytes and the selected path's resolved target
and file identity. Handled pre-replacement
failures leave the existing file unchanged and clean the helper's staging file;
new empty parents can remain. Forced termination can leave a staging file. This is
not a hostile-filesystem sandbox or power-loss durability guarantee: **do not edit
config or run setup concurrently**; the final check/replacement is not a lock.

On **Windows**, setup reuses native directory pins to prevent ancestor rename,
rejecting reparse ancestors/targets, hardlinked or read-only files, device/alias
components and existing writer/delete handles during reads. It compares file
identity, edit metadata, bytes and owner/group/DACL snapshots before commit.
The initial path-to-handle comparison uses creation time: CPython 3.12.10 reports
creation time as `lstat().st_ctime_ns` but change time as `fstat().st_ctime_ns`.
Handle-to-handle comparisons still check change time during reads and before commit;
access-time changes alone do not count as edits. This distinction is covered by
portable metadata regressions in `python3 -B tests/test_windows_keybind.py`, not
native Windows acceptance. Source checked 2026-11-09:
[CPython 3.12.10 path-stat compatibility](https://github.com/python/cpython/blob/v3.12.10/Modules/posixmodule.c#L2138-L2150)
and [handle metadata](https://github.com/python/cpython/blob/v3.12.10/Python/fileutils.c#L1108-L1127).
**Existing configs retain their original ACL without conversion.** Auto-inherited
DACLs (`SE_DACL_AUTO_INHERITED`, `0x0400`), including protected auto-inherited
descriptors, use the staged replacement described below. Legacy unprotected
(`0x8004`) and protected non-auto-inherited (`0x9004`) descriptors instead use
an **in-place append**: `ReplaceFileW` can add parent grants or change descriptor
control bits for these descriptors even after exact staging readback.
An already-configured binding remains a no-op on either path.

The append path requires a strict byte extension of the original config; it
cannot rewrite or truncate existing content as an update. It opens only the
existing file with `GENERIC_READ | GENERIC_WRITE`, `OPEN_EXISTING`,
`FILE_FLAG_OPEN_REPARSE_POINT` and **no sharing**. Existing readers, writers or
delete handles prevent that open; new data readers/writers/deleters are excluded
until the handle closes. Ancestor pins remain held. Before writing any suffix,
the held handle must match the original identity, edit metadata, bytes and exact
owner/group/DACL. After writing and `fsync`, the same handle verifies the complete
bytes, size, file identity, safe attributes and exact security descriptor again.
Setup does not create staging, replace/recreate the target, or set its ACL on
this path. File identity and original bytes remain intact; edit timestamps may change.

A short write, flush failure or final verification error fails setup, never
reports success. Rollback truncates only the appended suffix, and only if
readback still proves the original prefix, a recognized suffix, file identity and
exact descriptor. It then flushes and verifies the restored bytes. If rollback
cannot complete or be verified, stderr names the target and original byte length,
warns that appended bytes may remain, and requires inspection of bytes and
owner/group/DACL before retrying. No recovery copy is created for in-place append.
**This append is not atomic or termination/power-loss safe**: interruption can
leave a partial binding. Inspect and repair that suffix before retrying; malformed
TOML is refused. Do not edit or run setup concurrently. Sharing does not exclude
all metadata/security access and is not a hostile-filesystem sandbox.
If setup refuses, manually add the [README launch bindings](../README.md#add-the-launch-binding-reload-and-open)
using `crossroads-windows` for Select and `crossroads-agent-windows` for Agent,
with a method preserving file identity and
ACL. Do not enable inheritance or loosen permissions to make setup work.

For auto-inherited replacement, existing owner/group/DACL information is applied
to exclusive staging at creation with inheritance temporarily blocked, so no
additional parent grants expose config bytes. Before writing, the still-empty
staging file receives the original DACL
and protection state via low-level `SetFileSecurityW`; a handle-based readback must
match the original owner/group/DACL snapshot byte-for-byte, including inheritance
control bits. Restoration/readback failure closes and removes staging without
changing the config. This deliberately uses the older descriptor setter, not
`SetSecurityInfo`, which recomputes inheritance. New files/directories inherit
Windows parent security rather than Unix mode bits; creation does not convert the
resulting ACL. Later updates select replacement or append from that descriptor
(an unchanged binding still returns a no-op). Auto-inherited existing files use
`ReplaceFileW` with **no flags that ignore ACL/merge errors**; replacement failure
never falls back to in-place writing.
A concurrent creation cannot be replaced when creating a new config.
Win32 replacement can fail partially: a private recovery directory provides the
backup destination. On a partial failure, staging and any backup are retained;
stderr names their locations for manual recovery. After successful replacement,
the final owner/group/DACL descriptor must also match the original byte-for-byte
before the backup is deleted or success reported. A mismatch or readback error
retains the original backup and any remaining staging, reports recovery paths,
and fails without retrying, rewriting ACLs or automatically restoring the file.
Do not discard recovery files before inspecting the failure. This final check
detects an unexpected result; it cannot undo a replacement's exposure window.
Ordinary pre-replacement failures remove owned staging; empty new parents can remain.
The final file check/replacement is **not a hostile-filesystem lock**, and audit
SACL/power-loss guarantees are not claimed. Do not edit or run setup concurrently.
Portable staging regressions cover legacy, auto-inherited and protected descriptors,
restore/readback failures and cleanup. Commit regressions cover no-op/new-file
behavior, exact final verification and recovery retention on replacement errors.
Portable append regressions cover legacy/protected routing, invalid transforms,
metadata/bytes/ACL drift, short writes, IO/readback errors and safe rollback or
explicit manual recovery. Native replacement fixtures establish modern inheritance
only on synthetic test files. Separate unchanged legacy/protected descriptors
exercise actual setup, byte-prefix/identity/security preservation and idempotency;
native append checks also cover sharing exclusion, concurrent changes and flush
rollback. `scripts/build-windows.py` runs `tests/test_windows_keybind.py` in its
existing native gate. The [post-tag native CI](releases.md#post-tag-windows-helper-checkpoint)
passed on Windows; it was not run natively on the Linux documentation host.
Append API contracts checked 2026-11-10: the `CreateFileW` sharing/open rules below,
[CRT handle ownership](https://learn.microsoft.com/en-us/cpp/c-runtime-library/reference/open-osfhandle?view=msvc-170),
[CPython 3.12.10 unbuffered write/truncate](https://github.com/python/cpython/blob/v3.12.10/Modules/_io/fileio.c),
and [Windows `fsync` via `_commit`](https://github.com/python/cpython/blob/v3.12.10/Modules/posixmodule.c#L371)
([CRT flush contract](https://learn.microsoft.com/en-us/cpp/c-runtime-library/reference/commit?view=msvc-170)).
Native API contracts checked 2026-11-09: Microsoft's
[CreateFileW security/sharing rules](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew),
[GetKernelObjectSecurity](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-getkernelobjectsecurity),
[protected staging DACLs](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-setsecuritydescriptorcontrol),
[low-level descriptor restoration](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-setfilesecurityw)
(marked obsolete by Microsoft),
and [ReplaceFileW preserved attributes, error flags and partial failures](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew)
(pages updated 2025-07-01). These are API evidence, not native test results.
Microsoft's [automatic-inheritance contract](https://learn.microsoft.com/en-us/windows/win32/secauthz/automatic-propagation-of-inheritable-aces)
(updated 2025-03-12) describes `SetSecurityInfo` inheritance recomputation; neither
that behavior nor a successful creation is proof of an exact descriptor copy.
The temporary fallback follows [Rust 1.99.1 `temp_dir`](https://doc.rust-lang.org/1.99.1/std/env/fn.temp_dir.html).
Windows action/path contracts were rechecked on 2026-11-09 against Herdr v0.9.5;
the earlier compatibility evidence below retains its original scope/date.

The action checks **both** `prefix+f` and `prefix+a` before any config-content
write. A conflict on either key aborts the entire update without adding even a
free binding; the error names the conflicting combination. The action refuses
occupied keys in built-in configured bindings or custom
commands, including arrays and whitespace-equivalent spellings, and unmodified
`f` or `a` reserved as a prefix (including `extra_prefixes`). Uppercase and modified
keys are distinct; setup does not implement a full host key parser. Malformed
relevant structures fail closed. An existing identical shell command (including
omitted `type`, which defaults to shell) is retained, but all other entries and
both keys are still checked. If both are correct, setup is a no-op; if one is
correct and the other free, only the missing binding is appended. Wrong launch
commands or types conflict even alongside a correct duplicate. Defaults for
Herdr 0.9.1/0.9.3/0.9.5 leave `prefix+f` free.
The legacy `[keys.indexed]` table is validated separately: optional `tabs`,
`workspaces`, and `agents` strings must be empty or modifier combinations. These
expand only to direct number keys 1–9, so they cannot occupy either launch key; their
original bytes are preserved. Unsupported fields, non-string values, and invalid
modifier combinations are refused without rewriting the config.
No existing binding is removed or overwritten.

**Manual alternative/conflicts:** check both `prefix+?` and your existing config,
then use the README TOML examples with other free keys if either key is occupied.
Follow [Herdr's versioned configuration guide](https://github.com/herdrdev/herdr/blob/v0.9.3/docs/versions/0.9.1/website/src/content/docs/configuration.mdx)
and `herdr --help` for the resolved config path. Preserve custom/default navigation
and close bindings, including `prefix+g`, `prefix+t`, and `prefix+x` (close pane).
Reload explicitly after manual changes as well. Uninstall does not remove this
host entries; remove only your Crossroads entries manually if no longer wanted.

Herdr v0.9.1, v0.9.3, and v0.9.5 have no native install-time launch-binding
mechanism; Crossroads supplies an opt-in action instead. The host
`[[keys.command]]` entry uses `type = "shell"` to run the pane-open command
detached. Plugin-owned `keymaps.jsonc` only controls the UI after launch and
cannot provide this host shortcut. The 2026-11-10 user report above verifies a
bounded Windows setup/reload/key-launch sequence; the documentation audit itself
did not edit personal configuration or invoke Herdr. Earlier isolated installation
and popup evidence below does not verify that sequence.

Source compatibility checked 2026-10-16 against Herdr v0.9.1
(`065ef9d6a531c49fb8bee7e818ef837065b21ee9`), v0.9.3
(`7b116c05bfda646af39d2524c54e70c751f57ee8`), and v0.9.5
(`2ecf19a92fc3a7fff75b6ce3655ef04f4625ec01`);
primary contracts:

- [Versioned config path, custom command syntax and reload guide](https://github.com/herdrdev/herdr/blob/v0.9.3/docs/versions/0.9.1/website/src/content/docs/configuration.mdx)
- [Default prefix and bindings](https://github.com/herdrdev/herdr/blob/v0.9.5/docs/next/website/src/data/config-reference.json)
- [Plugin manifest schema (no host key bindings)](https://github.com/herdrdev/herdr/blob/v0.9.1/src/app/api/plugins/manifest.rs)
- [Managed installation and pane-open CLI](https://github.com/herdrdev/herdr/blob/v0.9.5/src/cli/plugin.rs)
- [Action argv schema and valid hyphenated IDs](https://github.com/herdrdev/herdr/blob/v0.9.5/src/app/api/plugins/manifest.rs)
- [Asynchronous action execution and captured logs](https://github.com/herdrdev/herdr/blob/v0.9.5/src/app/api/plugins/runtime.rs)
- [Relative argv resolution against plugin root](https://github.com/herdrdev/herdr/blob/v0.9.5/src/plugin_command.rs)
- [Rust 1.99.1 Command executable extension rules](https://doc.rust-lang.org/1.99.1/std/process/struct.Command.html#method.new)
- [Action invoke and log list --plugin syntax](https://github.com/herdrdev/herdr/blob/v0.9.1/src/cli/plugin.rs)
- [Config-path presence precedence](https://github.com/herdrdev/herdr/blob/v0.9.5/src/config/io.rs)
- [Menu reload updates the client and requests server reload](https://github.com/herdrdev/herdr/blob/v0.9.5/src/client/shell/actions.rs#L69-L78) (checked 2026-11-10)
- [Binding normalization, shell default, and reserved prefix keys](https://github.com/herdrdev/herdr/blob/v0.9.5/src/config/keybinds.rs)
- [Legacy indexed table fields](https://github.com/herdrdev/herdr/blob/2ecf19a92fc3a7fff75b6ce3655ef04f4625ec01/src/config/model.rs#L857-L866)
- [Indexed number expansion](https://github.com/herdrdev/herdr/blob/2ecf19a92fc3a7fff75b6ce3655ef04f4625ec01/src/config/keybinds.rs#L998-L1036) and [modifier syntax](https://github.com/herdrdev/herdr/blob/2ecf19a92fc3a7fff75b6ce3655ef04f4625ec01/src/config/keybinds.rs#L1231-L1279)

`python3 tests/test_setup_keybind.py` from the repository root covers manifest and
README contracts, isolated subprocess success/idempotence/path selection, conflict
and malformed-config rejection, permissions/comment and symlink preservation,
dangling/loop/nonregular target rejection, and injected staging/replace,
concurrent-edit and path-redirection failures under `/tmp/opencode`.
These isolated tests do not invoke real Herdr, write personal config, reload or
launch a host shortcut. The later user report above supplies separately bounded
manual evidence; historical installation/runtime receipts below remain unchanged.

## Requirements and local use

Use a trusted checkout and trusted asset source on Linux x86_64 with glibc or
macOS 15.0+ (Apple Silicon/Intel), with
Python **3.11+**, standard library only. An existing `curl` on `PATH` is preferred
for public downloads; it is optional, and Python's urllib is used only when curl
is absent. No Rust/Cargo is required to install a prebuilt binary.
Git is required for Herdr's managed source checkout; plugin
runtime still requires `stty` and a running Herdr session (manifest minimum 0.9.1).
Python is an installation/setup/test prerequisite, not a popup runtime dependency.
No tooling is installed by this helper.

The installer requires the checkout version's archive and adjacent checksum
for exactly one target. The published Unix 0.3.1 pairs are:

```text
herdr-crossroads-0.3.1-x86_64-unknown-linux-gnu.tar.gz[.sha256]
herdr-crossroads-0.3.1-aarch64-apple-darwin.tar.gz[.sha256]
herdr-crossroads-0.3.1-x86_64-apple-darwin.tar.gz[.sha256]
```

`[.sha256]` denotes the additional checksum file, not a literal filename.
These 0.3.1 archives and checksums are publicly available from the release linked
above. Without an override, the installer requests assets from the checkout's
exact version; it never silently selects an older release. For unpublished
[0.4.0 preparation](releases.md#040-local-preparation), use the explicit override
below with freshly built, trusted local assets.
Selection uses the **running Python process architecture**, not physical hardware:
ARM64 selects `aarch64-apple-darwin`; an x86_64 process under Rosetta selects the
Intel asset. Actual Rosetta execution has **not** been proven. Older or unknown
macOS versions, unsupported architectures and Linux non-glibc hosts fail closed.
The macOS release build explicitly targets 15.0 on both architectures; this is an
approved deployment minimum, not proof of testing every supported OS version.
macOS assets are link-time ad-hoc signed, **not Developer ID signed or notarized**;
no Gatekeeper acceptance is claimed. Do not disable system security to install.

The [build helper](builds.md) produces these in `target/builds/`. From the trusted
checkout, the following **changes the runtime binary**, but does not link it:

```sh
CROSSROADS_ASSET_DIR=/absolute/path/to/trusted/assets python3 scripts/install-binary.py
```

When set, `CROSSROADS_ASSET_DIR` must be nonempty and absolute. An empty/relative
value or missing local file fails, never falls back to network. Only an absent
variable enables downloads. There is no arbitrary URL override, alternative-version
selection, configurable destination, authentication/token requirement, `gh`, or Cargo
fallback. Do not use `HERDR_PLUGIN_*` for this input: Herdr scrubs those variables
before build hooks, while preserving ordinary custom variables. Close Crossroads
before replacing its binary. Do not run concurrent installers/builds or allow
untrusted processes to modify the checkout or assets during installation.

The existing source-build route remains `cargo build --release --locked`, then
`herdr plugin link "$PWD"`. **Link does not run build hooks**; build or install
the binary first. Linking is user-global registration, not an isolated test.
See [README installation](../README.md#installation) for launch and
[update and uninstall](../README.md#update-and-uninstall) for local-link cleanup.
The isolated [native managed lifecycle test](#native-distribution-acceptance)
passed on Herdr 0.9.3; the later Windows personal-host report has the bounded scope
described above. Public CLI-install
and native public full-cycle evidence are recorded separately below.

## Validation and failure behavior

The installer reuses `scripts/check-version.py` read-only to require matching
canonical stable versions in Cargo manifest, lock package, and plugin manifest.
The selected archive and its adjacent checksum must exist. Checksum records must
be exactly lowercase SHA256, two spaces, the portable expected filename, and a
newline. Both archive and internal binary hashes are checked.

Public downloads prefer curl discovered with `shutil.which("curl")`. By default, curl retains
its native certificate-chain and hostname verification and trust configuration;
the installer does not disable verification, change Python's strict TLS settings,
or modify system trust. This permits environments where curl verifies a
TLS-inspection chain but Python rejects it (for example, the reported Python
3.14.4/OpenSSL 3.5.5 `Missing Authority Key Identifier` failure on GitHub's
redirected release-assets host). It is not a guarantee for every TLS-inspection
configuration: the selected client's trust must already be configured correctly.

Curl's first argument is `--disable` to ignore curlrc, and the installer sets
`--proto =https --proto-redir =https --disallow-username-in-url --location --fail
--silent --show-error --noproxy '*' --max-time 30`. HTTPS redirects (including
GitHub's signed asset URLs) are permitted; non-HTTPS or credentialed initial URLs
and redirects are rejected. Inherited proxies are disabled. Curl has a
30-second **total transfer deadline** per download. Only if curl is absent,
urllib uses Python's system TLS trust and its existing 30-second **socket
timeout**, not a total transfer deadline. Neither client retries, and a curl
failure never falls back to urllib. An installed curl that cannot execute or
does not support a required option also fails closed; no version detection or
tool installation is performed.

### Optional Windows Schannel revocation workaround

For Windows curl failures such as `CRYPT_E_NO_REVOCATION_CHECK` (`0x80092012`,
curl exit 35), the updated installer supports
`CROSSROADS_WINDOWS_SSL_REVOKE_BEST_EFFORT=1`. It is **disabled by default**:
only the exact value `1` adds `--ssl-revoke-best-effort`, and only on Windows.
Unset, empty, `0`, `false`, and all other values retain the strict default.
There is no automatic retry or fallback. This does not establish why revocation
failed, and does not change proxy behavior.

The option requires curl with the **Schannel TLS backend** to have this effect.
[curl 8.21.0's option documentation](https://github.com/curl/curl/blob/curl-8_21_0/docs/cmdline-opts/ssl-revoke-best-effort.md)
(checked 2026-11-09; option added in 7.70.0) describes ignoring revocation-check
failures caused by missing/offline certificate revocation-list distribution points.
Certificate-chain and hostname validation remain enabled, but **a revoked
certificate may be accepted when its revocation information is unreachable**.
This is not security-equivalent to strict revocation checking. Use it only if
your corporate security policy permits; prefer restoring revocation access.
It has no Schannel effect on other TLS backends and does not alter urllib's
secure behavior when curl is absent. Unsupported curl options still fail closed.

This option is included in the published `v0.3.1` installer and the public default
branch, not the immutable `v0.3.0` installer. Installing with `--ref v0.3.0` does
not gain it. A one-install PowerShell opt-in is:

```powershell
$previous = $env:CROSSROADS_WINDOWS_SSL_REVOKE_BEST_EFFORT
try {
    $env:CROSSROADS_WINDOWS_SSL_REVOKE_BEST_EFFORT = '1'
    herdr plugin install eisenhauer-dev/herdr-crossroads
} finally {
    if ($null -eq $previous) {
        Remove-Item Env:CROSSROADS_WINDOWS_SSL_REVOKE_BEST_EFFORT -ErrorAction SilentlyContinue
    } else {
        $env:CROSSROADS_WINDOWS_SSL_REVOKE_BEST_EFFORT = $previous
    }
}
```

The variable is process-scoped, inherited by the install hook, and restored or
removed afterward; no global environment or system TLS setting is changed.
This example has not been executed on Windows or against a corporate TLS proxy.

### Transfer bounds and payload validation

Both public-download paths use Python bounded reads: at most 64 MiB for the
archive and 1 KiB for its checksum, checked by reading at most one extra byte.
This also bounds unknown-length curl output without relying on `Content-Length`
or curl's version-dependent `--max-filesize` behavior. Curl children are killed
if still running and reaped on oversized output or read errors; pipes are closed.
Local `CROSSROADS_ASSET_DIR` mode invokes neither download client and retains its
existing local-file behavior. The expanded gzip payload is limited to 128 MiB in either mode.
Missing release/assets/checksums, HTTP/network/TLS failures and invalid payloads
fail before replacing the previous binary. Network access belongs only to
installation: opening/searching the runtime does not download or update anything.

The gzip tar must contain exactly four regular, non-sparse members named
`herdr-crossroads`, `herdr-crossroads.sha256`, `LICENSE`, and
`THIRD-PARTY-NOTICES.md`. Both notice files must match the trusted checkout's
bytes exactly except for the narrowly pinned historical inventories below;
missing, tampered or malformed notice payloads fail even if the
outer checksum was recomputed. Older two-member assets are no longer accepted.
Duplicates, unexpected members,
path traversal, absolute names, directories, symlinks, and hardlinks fail. No tar
paths are extracted. Linux requires a little-endian ELF64 x86-64 executable
header. Darwin requires a thin little-endian Mach-O64 executable with the selected
CPU and a bounded, unambiguous macOS `LC_BUILD_VERSION`, not iOS/simulator/Catalyst
or a binary requiring a newer OS than the host. These sanity checks do not prove
execution, publisher authenticity, signature trust or minimum-runtime compatibility.

The unchanged public `v0.1.0` assets instead contain `THIRD-PARTY-NOTICES.html`.
For version `0.1.0` only, the current installer accepts that exact four-member
layout when the HTML SHA256 is
`08b1ee55eea459afb4e0fe55c68ce91c2f1f815df9d1b9505ffecfdc9226b174`
and the trusted checkout's equivalent Markdown SHA256 is
`ba243d492753e7d6ce0832a14827d635c9066b354ed715456a492c46bde43e56`.
`LICENSE` must still match the checkout byte-for-byte, and all archive, checksum,
ELF and destination checks still apply. The installer retains the trusted
Markdown rather than HTML. Different HTML, another version, mixed layouts, or
changed Markdown are rejected; this is not general HTML compatibility. Future
inventory changes must explicitly reconcile this pin rather than bypass it.
The old source-SHA-pinned checkout continues using its own HTML installer and
trusted HTML notices unchanged. The earlier format conversion did not replace
the public asset. A 0.2.0 checkout instead requires 0.2.0 assets; it cannot silently
fall back to the public `v0.1.0` archive.

The released `v0.2.0` Linux/macOS archives retain the 78-package Markdown inventory
with SHA256 `ba243d492753e7d6ce0832a14827d635c9066b354ed715456a492c46bde43e56`.
For those three Unix targets and version `0.2.0` only, the installer also accepts
that exact notice when the trusted checkout contains the Windows-expanded
82-package inventory with SHA256
`293f66533f38f1e442c5ca1204f57ab8dce86c4864602c75066c2dd9b2a96e4e`.
It installs the released notice bytes beside the released binary, not the expanded
inventory. `LICENSE` still requires exact checkout equality; all other checks
remain unchanged. This exception does not accept modified inventories, other
versions, or Windows archives, and does not change any published asset.

After validation, all three payload files are staged in exclusive temporary
files in `target/release/`, flushed/synced, then individually atomically replaced:
`LICENSE` and `THIRD-PARTY-NOTICES.md` (mode 0644) first, then
`herdr-crossroads` (mode 0755). Keep both notice files with the installed binary
when copying or redistributing it. Existing symlink/nonregular destinations for
any payload and symlink directory ancestors
are rejected; directory operations are anchored to no-follow open directory
descriptors. Handled failures preserve the previous binary and clean only the
helper's own staging files. A later replacement failure may leave updated notices
beside the previous binary: this is not a three-file transaction. Newly created empty `target/release` directories may
remain after an I/O failure. Forced termination can leave a staging file; this is
not a power-loss durability or rollback guarantee.

Checksums detect corruption, **not publisher authenticity**. Trust both the
checkout (its hook executes code) and asset source. Local artifact evidence is
Linux x86_64 glibc 2.43; no older/public Ubuntu runtime or minimum glibc is proven.
See [build verification limits](builds.md#runtime-and-verification-limits).
The [license inventory](releases.md#license-inventory-and-verification)
covers the active Cargo graph, Rust's upstream standard-library notices, and
exact installed system package copyright/full-license records, plus verified
glibc 2.43-2ubuntu2.4 startup linking exception headers. Final matching binary/link-map
review and repackaged-asset verification remain release gates; those exceptions
do not extend to other sources or versions merely because linkage is dynamic.

## Herdr source resolution

Herdr v0.9.3 and v0.9.5 (also verified in v0.9.1) accept `OWNER/REPO[/SUBDIR]`, generate
`https://github.com/OWNER/REPO.git`, and fetch the supplied `--ref` before
checking out `FETCH_HEAD`. A single slug such as `herdr-crossroads` fails usage;
it does not resolve from a plugin registry.

The primary installation syntax is
`herdr plugin install eisenhauer-dev/herdr-crossroads`. It follows the public default
branch; its version-pinned hook requires matching published assets. This unpinned
`0.1.0` command passed isolated public CLI installation; pinned native navigation
was tested separately, as recorded below.
See [README installation](../README.md#installation) for the explicit source
clone/build/link alternative.

**Publication order matters:** do not move the default branch to a new version without
matching approved assets available, unless a separately approved, controlled
publication window explicitly handles that gap. Otherwise the normal install
command fails closed. Keep this 0.4.0 checkout off the default branch until
the [0.4.0 promotion requirements](releases.md#040-local-preparation) are met.
To pin the released four-target source, use
`herdr plugin install eisenhauer-dev/herdr-crossroads --ref v0.3.1`, noting that
this omits the later Windows ACL helper fix. The unpinned default-branch route
includes that fix while still installing 0.3.1 binary assets. The older Linux/macOS
`--ref v0.2.0` fallback retains its historical behavior. Close the popup before update/reinstall;
Herdr 0.9.5's `herdr plugin update herdr-crossroads` follows the installed source
ref (an unpinned install follows default HEAD). To return to published Linux
0.1.0, reinstall with `--ref v0.1.0` and its retained matching assets. Prefer a
reviewed full commit SHA when a mutable tag is insufficient for your trust model.
Plugin config/state is retained; launch-binding setup stays separately opt-in.

For the retained published test prerelease, the public pinned syntax is
`herdr plugin install eisenhauer-dev/herdr-crossroads --ref v0.0.2`
with `CROSSROADS_ASSET_DIR` absent. Set the absolute local override to use trusted
offline assets instead. Use `--ref v0.0.1` to select the retained earlier prerelease.
Noninteractive callers additionally need `--yes`; review the
source, manifest, and assets before approving hook execution.

Herdr v0.9.3 executes build argv in the manifest root before moving the checkout
and registering with the live `plugin.link` API. In v0.9.5, install moves the
checkout into a managed generation first, builds there, then directly persists
registration in the XDG configuration's `herdr/plugins.json`, even with
a live server. This is the normal v0.9.5 install mechanism, not a connection-error
fallback; installed-plugin lookup still uses `plugin.list`. The registry is a
JSON array of installed-plugin records including enabled state and GitHub source
metadata. A build failure prevents registration and removes the failed managed
checkout; changing the manifest during the build also aborts installation.

Primary source contracts (Herdr **v0.9.3**, checked 2026-10-13):

- [Source parsing, ref checkout, hooks, environment scrubbing and registration](https://github.com/herdrdev/herdr/blob/v0.9.3/src/cli/plugin.rs)
- [Upstream local Git rewrite and failure fixtures](https://github.com/herdrdev/herdr/blob/v0.9.3/tests/cli/plugins.rs)
- [Fake CLI API ping contract](https://github.com/herdrdev/herdr/blob/v0.9.3/tests/cli/harness.rs)
- [Protocol version 22](https://github.com/herdrdev/herdr/blob/v0.9.3/src/protocol/wire.rs)
- [XDG configuration/state roots](https://github.com/herdrdev/herdr/blob/v0.9.3/src/config/io.rs)

Additional primary contracts (Herdr **v0.9.5**, checked 2026-10-15):

- [Install ordering, direct persistence and uninstall](https://github.com/herdrdev/herdr/blob/v0.9.5/src/cli/plugin.rs)
- [Registry JSON array serialization and strict reads](https://github.com/herdrdev/herdr/blob/v0.9.5/src/persist/plugin_registry.rs)
- [Installed-plugin and GitHub source record schema](https://github.com/herdrdev/herdr/blob/v0.9.5/src/api/schema/plugins.rs)
- [Live registry refresh](https://github.com/herdrdev/herdr/blob/v0.9.5/src/app/api/plugins/mod.rs)
- [Upstream managed-installation and shared-registry fixtures](https://github.com/herdrdev/herdr/blob/v0.9.5/tests/cli/plugins.rs)
- [Managed generation leases and reclamation](https://github.com/herdrdev/herdr/blob/v0.9.5/src/plugin_installations.rs)

## Automated release installation gate

`tests/test_release_install.py` takes an explicit Herdr 0.9.5 executable and the
host's packaged archive as positional arguments. CI pins the Herdr download and
SHA256 separately on Linux, native Apple Silicon and native Intel. This gate
passed on all three targets in the [historical 0.2.0 candidate runs](builds.md#current-020-three-platform-ci-evidence).
See the [0.3.1 checkpoint](releases.md#post-tag-windows-helper-checkpoint) for later CI;
these local-fixture gates are not public-download or live-popup acceptance.

It uses temporary HOME/XDG/config paths, a local Git fixture pinned by full commit,
file-only Git URL rewriting and trusted local assets. Real Herdr installs and
reinstalls the manifest through the normal managed CLI, checks source identity,
exact installed binary/notices/modes and config retention, then uninstalls.
All four full fake-host PTYs run against the **installed binary**; no real Herdr
server, client or popup starts. Rust/Cargo/rustup are denied on its restricted PATH.
Negative checks cover wrong architecture/format, both checksums, missing/extra/
unsafe/nonregular members, tampered notices, missing assets, simulated download
failure and symlink destinations while preserving the previous executable.
The optional setup helper is checked only against owned fixture config.

This tests local-asset installation/distribution, not public Crossroads release
downloads, a new-version update cycle, Rosetta execution or live popup routing.
`tests/test_release_install_helpers.py` checks fixture/checksum construction only.
Actual macOS Herdr live acceptance was **waived, not performed**; automated
installation/distribution was **not waived**. Public release-asset downloading
requires a later separately approved gate after manual publication.

## Focused verification

From the repository root, `python3 tests/test_install_binary.py` runs isolated
standard-library tests with synthetic ELF/Mach-O bytes. It covers exact
version selection, mocked pinned HTTPS downloads and fixture curl subprocesses,
curl preference despite Python strict-TLS errors, absent-curl TLS failure,
required curl security arguments, no fallback on curl failures/unsupported options,
Windows-only exact-value revocation opt-in (including malformed/disabled values),
retained HTTPS/deadline/size safeguards and absent-curl strict TLS behavior,
unknown-length bounded output and child/pipe cleanup, missing assets/network errors,
download/expansion limits, redirect transport/credential rejection, checksums,
malformed/member attacks, host/ELF/Mach-O rejection,
symlink rejection, and prior-binary preservation on validation/staging/replace
failures. No Herdr or Rust command is invoked and nothing is installed in the
live checkout. Curl transport/redirect policy is checked through its arguments,
not live HTTPS requests; fixture exit statuses simulate curl failures.
The credentialed-redirect boundary was additionally checked against upstream
[curl 8.18.0 option wiring](https://github.com/curl/curl/blob/curl-8_18_0/src/config2setopts.c#L1013-L1014),
[redirect parsing](https://github.com/curl/curl/blob/curl-8_18_0/lib/http.c#L3331-L3347),
and [username/password rejection](https://github.com/curl/curl/blob/curl-8_18_0/lib/url.c#L1755-L1765).
Synthetic success is not actual executable or TLS-inspection-environment verification.
Notice retention, missing/tampered/malformed notice members and notice-destination
symlinks are included. The historical 0.9.3 results below used earlier two-member
assets. On 2026-10-15 both real-Herdr harnesses passed with Herdr 0.9.5 and the
current four-member contract, checking delivered notice bytes and mode 0644.

`python3 -B -m unittest discover -s tests -p 'test_distribution*.py'` additionally
checks native-harness helpers without launching Herdr or downloading assets.
Portable historical fixtures cover notice hash/identity rejection, unchanged
archive bytes, slash search with `Search`/`Select` badges, and the `f` search
screens from `v0.3.0` and `v0.3.1`. They check retained filtering after the
first Enter, reopening, and strict current badge/search/notice expectations. A
mocked CLI boundary also checks the verified identity handoff to notice validation.
Synthetic fixture hashes are not released-runtime acceptance evidence.

The separate **main-owned, opt-in** harness requires approval and an explicit real
Herdr **0.9.3 or 0.9.5** executable and actual trusted release assets; other
versions are rejected:

The current default fixtures require matching `0.0.1` assets; historical `0.1.0`
assets are not selected or renamed.

```sh
python3 tests/test_herdr_install.py --herdr-bin /absolute/path/to/herdr --asset-dir /absolute/path/to/trusted/assets
```

Its default mode is not part of ordinary test discovery or CI. It creates only temporary local
Git repos/tags under `/tmp/opencode`, rewrites one fixture GitHub URL to `file://`,
denies every non-file Git protocol, isolates HOME/XDG/config/socket paths, and
inherits no runtime/session/plugin credentials. Its restricted PATH exposes real
Git/Python and denies Cargo/Rust. With 0.9.3, a fake protocol-22 API verifies the
installed binary and notices and echoes source metadata at exactly one
`plugin.link`; no registry file is permitted. With 0.9.5, the API must still
receive `plugin.list` and must not receive `plugin.link`. Instead, the harness
requires exactly one persisted plugin record with the expected ID/version,
minimum Herdr version, enabled state, GitHub owner/repository/ref/resolved commit,
and managed paths within isolated XDG storage, plus exact binary/notice bytes and
modes. It never opens a pane or registers with the current session. Negative asset/checksum/hash/
ELF-target cases must fail before registration, leave no registry file, and leave
no installed runtime. Only session-created fixtures
are cleaned. This tests the real CLI install lifecycle, not a real Herdr server or
plugin runtime, and cannot substitute for live runtime/release gates.

**Execution status (2026-10-13):** main verified all five real-Herdr 0.9.3 CLI
sandbox cases: success, missing asset, missing checksum, bad hash, and wrong ELF
target, using actual locally built release assets. No Rust commands, network,
real registry, or new session topology were used; temporary fixture cleanup
succeeded. The fake API is not a real Herdr server or plugin runtime. Older
v0.9.1 source evidence establishes contracts only, not execution. Isolated
synthetic installer tests also pass. At that checkpoint, the direct installation,
managed-install and host-link examples had not been executed against the personal
environment; the later bounded Windows source-link reports above are separate.
This fake-API run alone does not establish native installation;
the later native run below supplies that separately scoped evidence.

**0.9.5 status (2026-10-15):** all five cases passed with the current four-member
assets: success, missing asset, missing checksum, bad hash and wrong ELF target.
The old no-registry assumption was replaced with the upstream version-specific
contract, not with permission to skip registration checks. The real CLI used
only the isolated fake API/local Git fixtures and did not invoke Rust/Cargo or
change the personal installation.

## Regular 0.1.0 public installation

- On 2026-10-16 the regular Latest `v0.1.0` release published exactly four clean CI
  assets from reviewed source `490b0d74dc866b6ed83786f7aaa5657c35db5c51`. All four
  public downloads matched the [approved CI hashes](builds.md#regular-010-public-pipeline-evidence).
- The primary-owned real Herdr 0.9.5 native harness passed public installation
  after verifying `v0.1.0` against that source SHA and installing the exact SHA.
  Its isolated real server/client passed popup opening, search, stable-ID focus,
  reopening/closing, exact binary/notice checks, configuration retention, no
  Rust/Cargo, uninstall, owned shutdown and temporary cleanup.
- Separately, the actual unpinned README command
  `herdr plugin install eisenhauer-dev/herdr-crossroads` passed isolated Herdr 0.9.5
  CLI installation from main `9ed72efed62672a1cee087bb9d3e353cce52276b` after PR #10.
  Expected source commit, exact binary/notices and registry checks, uninstall and
  temporary HOME/XDG cleanup passed with only Git/Python on PATH and no Rust/Cargo.
  **No real server was started in this CLI check; it is not unpinned native navigation.**
- The merged main tree `a18018e4a56c60d7ba814e6e44a6de2d0a595db2` matches reviewed
  release source. The published archive SHA256 is
  `d55b5bc611f74a7f1a61de789428e01fcf9b414640153c796f10a6a8a049304e`;
  binary SHA256 is `63857e066f8e4c7821114107292e5e973aaab0b12144ab13b1a63e59611bace1`.
- Receipts: `target/regular-release/public-acceptance.json` and
  `target/regular-release/unpinned-installation.json` (ignored local evidence).
  These checks test one released runtime, not a second-runtime `0.1.0` upgrade
  cycle, personal-host setup or universal platform/runtime compatibility. The
  older `0.0.1 → 0.0.2 → 0.0.1` public update cycle below remains separate evidence.
- The remote release notes' installation-pending statement records the publication
  checkpoint; these subsequent checks do not rewrite those notes. The historical
  policy behavior-RED gap and unverified glibc DSC signature remain limitations.

## Public acceptance

The public test sequence `0.0.1 → 0.0.2 → 0.0.1` passed using separately built,
reviewed and approved public CI assets, before any first regular Linux release
`0.1.0`. Historical `0.1.0`/trailer-fixture results below remain separate evidence.
The fresh [0.0.2 CI build and artifact verification](builds.md#current-002-public-pipeline-evidence)
and subsequent publication preceded the actual public cycle.

Both harnesses also accept an explicit public mode. The pinned 0.0.1 CLI and
native single-version invocations passed. Only the owning main
session may run these after checking isolation and publication approval:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 tests/test_herdr_install.py --herdr-bin /absolute/path/to/herdr-0.9.5 --asset-dir /absolute/path/to/reviewed/release-assets --public-ref v0.0.1 --public-commit "$REVIEWED_COMMIT"
PYTHONDONTWRITEBYTECODE=1 python3 tests/test_distribution.py --herdr-bin /absolute/path/to/herdr-0.9.5 --asset-dir /absolute/path/to/reviewed/release-assets --public-ref v0.0.1 --public-commit "$REVIEWED_COMMIT"
```

Set `REVIEWED_COMMIT` to the reviewed full 40-character commit SHA of the approved
tag and replace the absolute path placeholders before use. `--asset-dir` in public mode
holds the independently reviewed reference archive/checksum, **not** an installer
override. The harness removes `CROSSROADS_ASSET_DIR`, removes fixture Git rewrites,
allows only HTTPS Git, and uses the fixed public
`eisenhauer-dev/herdr-crossroads` repository. A canonical `vX.Y.Z` release tag and
full lowercase approved commit SHA are mandatory together. Before installing,
the harness queries the exact `refs/tags/<tag>` and its peeled `^{}` record with
`git ls-remote --exit-code`. Lightweight tags must point directly at the approved
commit; annotated tags must peel to it. Missing, mismatched, duplicate, malformed
or unexpected records and failed lookups abort before any source build hook.
Herdr then installs using **`--ref <approved-full-commit-sha>`**, never the mutable
tag, eliminating a tag-move race between verification and checkout. The persisted
source `requested_ref` must therefore equal the full SHA, and `resolved_commit`
is still checked against that SHA afterward. Native result records distinguish
`verified_release_tag` from the installed `ref` (the SHA).

The reviewed checkout's agreed version still determines the binary asset route:
for version 0.0.1 the production installer fetches the exact archive/checksum
under Release `v0.0.1`, not a SHA-named Release. Binary/notice comparisons and
managed-path checks remain mandatory. No credentials, personal HOME/XDG paths or
inherited Git configuration are used. Herdr must be the explicit real ELF
executable and report **0.9.5**. HOME/XDG isolation is not a filesystem sandbox;
executing the approved commit's hooks still requires trusting its reviewed code.

The CLI harness uses its isolated fake API and checks public install/registration;
the native harness owns a real temporary server/client and checks download-route
installation, source metadata, exact binary/notice bytes/modes, popup navigation,
uninstall, retained state and owned shutdown. Native public mode uses a 200×50 PTY
and the unmodified public popup manifest, not the fixture-only 90% dimensions.
Both keep the restricted no-Cargo/Rust tool PATH and temporary HOME/XDG isolation
under `/tmp/opencode`. Neither creates public tags/releases or mutates the remote.
These single-version invocations test one real version only: they do **not** claim
second-runtime upgrade/return compatibility or run local synthetic negative-asset cases.
The emitted archive hash identifies the reviewed reference archive; binary bytes
are compared with that reference. Local fixture results remain separate evidence.

### Public install/update/return cycle

The native harness additionally supports the real `0.0.1 → 0.0.2 → 0.0.1` cycle
on Herdr **0.9.5**. This is separate from both the public single-version pinned
mode above and the offline synthetic `0.1.1` trailer fixture below. **This cycle
passed on 2026-10-16 with approved published assets and manual primary confirmation
at the checkpoint.** Reexecution still requires asset review, explicit approval
and the external main freeze described below. No local version change,
tag, Release, main change or publication is performed by the harness.

```sh
PYTHONDONTWRITEBYTECODE=1 python3 tests/test_distribution.py --herdr-bin /absolute/path/to/herdr-0.9.5 --asset-dir /absolute/path/to/reviewed/release-assets --public-ref v0.0.1 --public-commit "$REVIEWED_INITIAL_COMMIT" --public-update-ref v0.0.2 --public-update-commit "$REVIEWED_UPDATE_COMMIT" --public-main-commit "$REVIEWED_INITIAL_MAIN_COMMIT"
```

Replace the placeholders with two separately reviewed full lowercase 40-character
release commits and actual asset paths. `REVIEWED_INITIAL_COMMIT` is the 0.0.1 tag
commit `1610de9c969a487bb639881cd0c71fe1ee0e3ee2`, while
`REVIEWED_INITIAL_MAIN_COMMIT` is the separately reviewed initial main commit
`24e60502de675ca1d6d501ae1cc03421276a03c4`. That initial main identity is historical;
the same cycle cannot simply be rerun against today's main. Recheck and separately
approve actual main identities before execution.
`--public-main-commit` is cycle-only and defaults to the initial release SHA when
omitted. The optional `--public-update-main-commit` predeclares the update main SHA
and requires the initial-main flag plus both release pairs. Omit it when the actual
update merge SHA is not yet known; authorize that reviewed SHA at the checkpoint.
All SHAs must be full lowercase 40-character values. The second ref/commit pair is opt-in and requires
the complete first pair. Cycle versions must be exactly `v0.0.1` and `v0.0.2`,
with distinct commits, binary hashes and archive hashes. Both version-specific
archives and their adjacent `.sha256` files must already coexist in `--asset-dir`.
They are immutable reference inputs, not download overrides. No synthetic trailer
is created in either public mode. Before starting the owned server or installing,
both archives/checksums/notices and both public tag-to-reviewed-commit bindings
are checked. Incomplete/floating inputs, missing or unexpected remote records,
and mismatched bindings fail closed.

The owning primary/operator controls the sequence and stdin manually:

1. Obtain approval for execution against the reviewed initial main commit. Hold an
   **exclusive main freeze during the entire initial unpinned operation, including
   checkout and hook execution**. The harness verifies public default `HEAD` is
   `refs/heads/main` at the exact initial reviewed main commit, then runs
   `herdr plugin install eisenhauer-dev/herdr-crossroads --yes` **without `--ref`**.
2. After installation assertions and successful initial native navigation, the
   harness prints a checkpoint naming the required reviewed `0.0.2` commit and
   waits on its original stdin, preserving the same isolated HOME/XDG/session.
   Only after the user separately authorizes that concrete remote `0.0.2` change
   may the primary arrange publication/main transition outside the harness.
   The initial freeze may be released at this checkpoint. Establish an exclusive
   freeze at the reviewed actual update main commit before confirming; it may be
   a merge commit distinct from the approved 0.0.2 release/tag commit.
3. Send exactly `update <REVIEWED_UPDATE_RELEASE_SHA> <REVIEWED_ACTUAL_MAIN_SHA>`
   followed by newline to that stdin. The release SHA must match the supplied
   update release, and any predeclared update main SHA must match the actual main
   SHA. The legacy `update <SHA>` form remains accepted for the predeclared main
   SHA, or the update release SHA when no main SHA was predeclared.
   EOF, other text or an unterminated confirmation aborts without executing
   update. Keep stdin interactive or retain a primary-owned writable stdin pipe;
   do not prefill confirmation, close stdin or use an automatic approval feeder.
   The harness does not poll main or mutate the remote. It verifies the update tag
   against its release SHA and default main against its separate approved main SHA,
   then runs the actual
   `herdr plugin update herdr-crossroads --yes` (no `--ref` exists on update).
4. After update assertions/navigation, the harness returns using the existing
   tag-verified `install --ref <REVIEWED_INITIAL_COMMIT>` path. This return does
   not require moving main back. Uninstall, retained-state and owned shutdown
   checks complete the same session's cycle.

Each unpinned operation has exact main and tag checks before and after execution.
Its `resolved_commit` must equal the approved main SHA; pinned return instead
resolves to the initial release/tag SHA. Tags always bind to release SHAs, not
necessarily to main's merge commits.
**These checks do not eliminate a branch race**: hooks could execute an unreviewed
checkout if main changes between checks, even if it later changes back. Exclusive
main ownership/freeze throughout checkout and hooks is a required external safety
condition, not a guarantee implemented by this harness. Do not run the cycle when
that condition cannot be maintained. Release tags must also remain reviewed and
stable; postchecks detect changes but cannot undo executed hooks.

The source contract was checked against Herdr **v0.9.5**, 2026-10-16:
[`plugin_update` and `git_checkout`](https://github.com/herdrdev/herdr/blob/v0.9.5/src/cli/plugin.rs)
reuse the installed requested ref, fetching `HEAD` when absent;
[`PluginSourceInfo`](https://github.com/herdrdev/herdr/blob/v0.9.5/src/api/schema/plugins.rs)
omits `requested_ref` on serialization when absent. The harness requires that
field to be **absent**, not JSON `null`, after initial install/update, and equal
to the exact initial SHA after return. Resolved commit/version, source identity,
managed path, binary and notice bytes/modes, registry and navigation assertions
remain mandatory at every step, as do retained state, no Cargo/Rust, unchanged
reference assets, uninstall and owned shutdown. Receipts distinguish `install`,
`update`, and `return`, with reviewed release tag and archive/binary hashes;
per-step receipts alone do not prove final cleanup or independent acceptance.

#### Historical versus current native test contracts

The native harness explicitly pins the Linux public candidates for `0.0.1`,
`0.0.2`, `0.1.0`, and `0.2.0` in `tests/test_distribution.py`. Historical handling
requires the complete recorded version, source commit, archive SHA256, and binary
SHA256 identity, not just an old version, environment flag, or detected UI text.
The CLI harness uses those same pins after verifying its installed source record
and before checking delivered notices; it does not select a screen/input profile.
The cycle admits only its recorded release/main commit identities above; a new
main merge is not automatically a historical candidate. The single-version
0.1.0 profile uses release source `490b0d74dc866b6ed83786f7aaa5657c35db5c51`;
0.2.0 uses `e928b5735e511fd1204ccbe4ae19b5f5fce31791`, archive SHA256
`94aed6036ed0f06ef57c3af30569e78a3daa7bf59a9b56a920a02e0593db771c`, and binary SHA256
`789c7db6cd33df074205dc66fa7cf96996b9bca50899348996f9a45ccdb09907`.

Those source trees use `/` to search and `Search`/`Select` badges. Their immutable
notice bytes are validated against the pinned HTML hash (0.0.1–0.1.0) or Markdown
hash (0.2.0) documented above, not
against today's expanded GNU notice inventory. `LICENSE` still matches the
original checkout bytes; archive structure/checksums, binary bytes, installed
notice hashes/modes, source/path guards and focus/cleanup checks remain required.
Unknown identities cannot opt into those notice exceptions or the slash-search flow.

The public `v0.3.0` and `v0.3.1` screen profile is separate: it requires the exact
version and installed tag commit pinned in `tests/test_distribution.py` and does
not change notice or artifact validation. Both use `f` to search and show
`MODE: SELECT` before, during, and after editing. Only while editing do they show
`Enter/Esc: select  Backspace: erase`. The first Enter retains the filter; the
second focuses the selected pane. These tags do not have an Agents view.

Other candidates retain the current contract: current Markdown bytes, `f` search,
`MODE: PANES`, and `Enter/Esc: panes  Backspace: erase` while editing. The shared
screen reader defaults to the current labels; it never auto-detects historical
compatibility.

These helper regressions and retained-archive checks do not rerun public
installation/cycles, certify old releases as current candidates, or change
the production installer's notice exceptions or fallback route.

**Execution evidence (2026-10-16):** the owning primary completed the full public
cycle on Herdr 0.9.5, using a 200×50 PTY and the unmodified public manifest:

| Operation | Installed source commit | Binary SHA256 |
| --- | --- | --- |
| Unpinned install, 0.0.1 | `24e60502de675ca1d6d501ae1cc03421276a03c4` | `145898e7e925df0576af9b124afd8c76c2241f2d5ad64691164ec2eb3a029b41` |
| Actual unpinned update, 0.0.2 | `80a15b34bbfc247b26f8f9737e8d84ba76a71e1d` | `588f25fef39752bfaab8218768e8587afcc067a71fca2dfff5d6af27b103f015` |
| Pinned return, 0.0.1 | `1610de9c969a487bb639881cd0c71fe1ee0e3ee2` | `145898e7e925df0576af9b124afd8c76c2241f2d5ad64691164ec2eb3a029b41` |

The primary confirmed the checkpoint only after successful initial native
navigation and the separately authorized [PR #8 merge](https://github.com/eisenhauer-dev/herdr-crossroads/pull/8).
The actual update main commit's tree `10096479692e19c0ab4aa8d41117f45954c04629`
matched reviewed 0.0.2 release source `c24df0876dae2a219bb833695829f7dc99433ae2`
exactly. Main and release identities remained distinct and strictly checked;
the primary maintained the required external freeze during each unpinned
checkout/hook operation. Initial install/update had absent `requested_ref`;
return used the exact 0.0.1 release SHA.

Every step passed opening, search, stable-ID focus, reopening/closing, exact
binary/notice bytes and modes, retained configuration/state markers and no
Rust/Cargo invocation. Real public source/downloads were used; all four assets
per release matched their approved hashes. Uninstall, empty registration, owned
server/client shutdown and temporary HOME/XDG/session/confirmation-pipe cleanup
passed. Receipts: `target/public-cycle/acceptance.json` and
`target/public-cycle/main-transition.json` (local ignored evidence).

This verifies the actual public lifecycle, not regular-release approval. The historical source-policy
behavior-RED timing gap, unverified glibc DSC signature and uncertain root cause
of the unchanged CI transport-fixture failure remain documented limitations.
The live fork-negative test was expressly waived; the actual internal-positive
source-policy run passed, not live fork rejection. Post-merge
[main CI run 38878662737](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/38878662737)
passed in 4m 5s at exact merged commit `80a15b34bbfc247b26f8f9737e8d84ba76a71e1d`,
including formatting, Clippy, Rust/helper tests, the builder-profile gate, build,
all four full PTYs, packaging and upload.

## Local 0.0.1 preflight

On 2026-10-16 the freshly built local `0.0.1` archive passed both isolated Herdr
0.9.5 harnesses: five CLI cases (success, missing asset, missing checksum, bad
hash, wrong target) and the native offline lifecycle with opening, search/focus,
replacement/return, notice retention, uninstall and owned shutdown. HOME/XDG and
the session were temporary under `/tmp/opencode`; personal configuration was not
used. Archive SHA256 is
`93a61fa1972774b7f3c92bc5c1f799752efb3b2a510f3661407971438fabd6c1`, binary SHA256
`4db948b2abaf09c9d9899274fcba8174116130b53245de5e664e6846fd2bd998`.
The replacement still used the explicitly synthetic offline `0.1.1` trailer
fixture, not a real second runtime. Neither public mode nor the actual Herdr
update command was executed. These are local preflight results, not public
acceptance or release approval; the public cycle was still open at that preflight
checkpoint and passed later as recorded above.

### Pipeline-asset local trial

On 2026-10-16 main repeated both isolated Herdr 0.9.5 harnesses using the exact
downloaded [0.0.1 public pipeline artifact](builds.md#current-001-public-pipeline-evidence):
archive SHA256 `5750e503cfff7447538f92d3b96f4d60f211a1f3788d0420246cd0bc7b76d31e`,
binary SHA256 `145898e7e925df0576af9b124afd8c76c2241f2d5ad64691164ec2eb3a029b41`.
All five real-CLI local cases passed (success, missing asset, missing checksum,
bad hash, wrong target). The native offline cycle
`0.0.1 → synthetic 0.1.1 → 0.0.1` passed opening, search/focus, notice retention,
uninstall and owned shutdown in temporary HOME/XDG/session paths under
`/tmp/opencode`.

This passed the release-procedure **local trial with a public pipeline asset**,
not released-asset installation, public source/download mode, or the real public
`0.0.1 → 0.0.2 → 0.0.1` cycle. The replacement is still the synthetic trailer
fixture; the actual `herdr plugin update` command was not executed. No tag or
GitHub Release existed at the time of this trial. Subsequent 0.0.1 publication
and the later full public cycle are recorded above. Regular-release approval was
still open at that checkpoint; the subsequent `0.1.0` publication and installation
checks are recorded separately above. This does not extend the recorded runtime
or license/security scope.

## Dual-profile local acceptance

On 2026-10-16 both opt-in harnesses passed again with Herdr 0.9.5 and the
repackaged dual-builder notice inventory. The CLI harness passed all five local
success/failure cases. The native harness passed installation, popup search and
exact target focus, replacement with the test-only 0.1.1 trailer fixture, return
to 0.1.0, notice retention, uninstall and owned shutdown. Personal configuration
and sessions were untouched; no network or Rust/Cargo ran in the sandbox.

| Recorded asset | SHA256 |
| --- | --- |
| 0.1.0 archive | `753dd33d796804d14474abb50c6cf8745cc82cd51d21f818e9a19662f5fef111` |
| 0.1.0 binary | `146d556e5afee59c61b0664b85457b16b31764d0662062ce553edc4374248c1c` |
| Canonical notices | `08b1ee55eea459afb4e0fe55c68ce91c2f1f815df9d1b9505ffecfdc9226b174` |

This is local distribution evidence, not execution of the public download mode
or a newly released runtime upgrade. At the time, public tag/assets and acceptance remained
pending. Earlier local-only-notice results below are historical evidence.

## Native distribution acceptance

`tests/test_distribution.py` is a separate, opt-in **real Herdr 0.9.3 or 0.9.5 server and
client PTY** test in an isolated named session under `/tmp/opencode`. Only the
owning main session may execute it with explicit approval:

```sh
python3 tests/test_distribution.py --herdr-bin /absolute/path/to/herdr --asset-dir /absolute/path/to/trusted/assets
```

It does not run through ordinary discovery or CI, use the personal session, or
fetch a public repository by default. Explicit absolute Herdr and trusted asset paths are
required. A fixture-only Git URL rewrite maps the selected owner/repository to
local Git data and denies all non-file protocols. Its clean HOME/XDG/environment,
disabled onboarding and host update checks, non-login `/bin/sh`, named sockets and restricted
tool PATH isolate the server and client. The client uses a 160×40 PTY; only the
temporary plugin manifest requests 90% popup dimensions. Cleanup stops only its
owned named session and waits for its owned client/server before fixture removal.

The test verifies exact manifest version, installed binary and notice bytes/modes and source ref/commit,
rendered opening and search, first Enter retaining the filter without host focus,
second Enter focusing the exact stable target pane ID and closing the popup,
replacement and return to the original version, and native uninstall. Close the
popup before replacement or uninstall: uninstall does not stop running plugin
panes. On 0.9.3, managed uninstall must remove its checkout. On 0.9.5, the test
requires an empty persisted registry after uninstall and verifies that the
server-pinned checkout still contains the expected binary and notices. Herdr
0.9.5 retains generation leases until consumers exit; later cleanup can reclaim
unused generations. This harness does not exercise that later reclamation. Both
versions must retain plugin config/state markers; remove only fixture-owned
retained data after shutting down the owned session.

Crossroads supplies no automatic updater. Herdr 0.9.3 has no `plugin update`
command; the opt-in public cycle above exercises the 0.9.5 command. Default offline managed replacement
uses `plugin install OWNER/REPO --ref <reviewed-ref>` again with matching trusted
local assets; returning to a previous ref needs its matching assets too. The
pinned public 0.0.1 CLI install and actual public cycle passed separately above.

The current original-version fixture uses the matching local `0.0.1` archive and
its unchanged binary; the historical runs below used `0.1.0`. The temporary
`0.1.1` fixture appends an inert marker to that same runtime
payload to distinguish hashes; it is **test data, not a released 0.1.1 binary or
proof of new-runtime upgrade compatibility**. Results record archive and binary SHA256 values. Version
changes and tags belong only in the temporary fixture repository, never in the
project manifests or project tags. No Rust/Cargo invocation is allowed in the
installation sandbox. Successful per-version results emit ref, resolved commit,
archive/binary SHA256, exact focused pane ID and a test-only version indicator.

Rendering checks read current cursor/erase-updated PTY cells, not historical
transcript substrings, and restrict evidence to the popup query and its first
12 table lines (the fixture allows at most three ordinary root shells). They are
text checks, not screenshots, glyph-fidelity tests or a general terminal emulator.
For the current popup profile, the search-editing check requires the editing
footer and a plain `MODE: PANES` badge. Navigation checks also accept
`MODE: PANES ▾` when the mouse affordance is shown.
Unsupported painting controls fail. The known `CSI ? 1016 $ p` pixel-mouse mode
query is non-painting and preserves cells/cursor; an unknown mode-query regression
still fails. Popup opening returns no pane ID: the harness
does not try to read it through ordinary pane APIs. A duplicate open must fail
after the first Enter with structured `ui_busy` and `popup pane is already open`.
After confirmed target focus, a single native `popup.close`
probe must report `popup_not_open`; an Ok response is a failure, not proof of
closure. Reopening an unfiltered popup and closing it with `q` also checks
repeatability before replacement/uninstall.

Risk-free helper validation is `PYTHONDONTWRITEBYTECODE=1 python3
tests/test_distribution_helpers.py` from the repository root. It tests fixture
archive/checksum preparation, fixture-only version changes and the current-cell
reader, without invoking Herdr, Git or Rust. Header-only bytes in these helper
tests do not prove executable behavior. These pure helper tests are a CI
gate; neither real-Herdr harness is included in CI or ordinary discovery.

**0.9.5 execution evidence (2026-10-15):** the real server/client test passed
`0.1.0 → test-only 0.1.1 → 0.1.0` with the current four-member assets. Opening,
search/filter retention, exact target focus, duplicate-open/closed-popup checks,
unfiltered reopening, replacement/return, delivered notice bytes/modes, retained
config/state markers, registration removal and owned-session shutdown all passed.
The server-pinned checkout remained valid after uninstall as required by 0.9.5;
later generation reclamation was not tested. No Rust/Cargo or network ran in the
sandbox, and the personal session was untouched. This local mode was rerun after
preparing public downloads, including all five real-CLI success/failure cases;
six pure helper tests passed before that recorded execution. The hashes below
identify that run, not every later repetition of the generated gzip fixture.
Public-mode execution was still pending at that time. The remaining older
table records historical 0.9.3 evidence.

| Recorded local fixture (2026-10-15) | Binary SHA256 | Archive SHA256 |
| --- | --- | --- |
| 0.1.0 | `146d556e5afee59c61b0664b85457b16b31764d0662062ce553edc4374248c1c` | `64ab7e9ef1f5f0821dda56daf0068566d047e28f0f677125addde1c876275e4c` |
| 0.1.1 (test-only trailer) | `b93fd1d4087f185e8799a79838485cfd2ba103349a5e8e1f9a7b62a5bb99dff6` | `745b4f8650d80ba900ff09522e1d4f1b619b4a3205aad377f81df1592ca6e2d3` |

**Execution evidence (2026-10-14):** the owning main session successfully ran
`PYTHONDONTWRITEBYTECODE=1 python3 tests/test_distribution.py --herdr-bin <absolute-real-herdr> --asset-dir <absolute-trusted-assets>`
from the repository root, after all three helper tests passed. The real Herdr
0.9.3 server and client rendered the popup at each step of
`0.1.0 → test-only 0.1.1 → 0.1.0`. Search showed the sole matching pane row;
first Enter retained the filter and host focus, duplicate opening returned
`ui_busy`, and second Enter focused the exact stable target ID. Native closure,
unfiltered reopening and `q` exit passed. Manifest/ref/local commit, binary mode
0755 and exact bytes were checked at all three steps; returning to 0.1.0 restored
the original hashes/ref/commit.

| Local fixture | Binary SHA256 | Archive SHA256 |
| --- | --- | --- |
| 0.1.0 | `146d556e5afee59c61b0664b85457b16b31764d0662062ce553edc4374248c1c` | `212bf28e4ab0096fee76efbf11ab776433654a72a79ecb99fc740271d8dcb578` |
| 0.1.1 (test-only trailer) | `b93fd1d4087f185e8799a79838485cfd2ba103349a5e8e1f9a7b62a5bb99dff6` | `6e9f5990743d76c7432fb4190354c7d38828d4958baff4d447a42f7df6595fc5` |

Actual CLI uninstall removed registration and the managed checkout while retaining
fixture config/state markers. Source/assets remained unchanged, no Cargo/Rust
commands ran, and owned server/client shutdown left no reachable sockets before
temporary cleanup. No personal session, project version/tag or real network was
used. This proves the defined local managed lifecycle, not a public endpoint,
published tag/asset, personal-host example, newly released runtime upgrade,
older glibc compatibility, independent review or final release acceptance.

The native contracts come from Herdr **v0.9.3**
[named-session paths](https://github.com/herdrdev/herdr/blob/v0.9.3/src/session.rs),
[session snapshots](https://github.com/herdrdev/herdr/blob/v0.9.3/src/app/api/session.rs),
[plugin popup opening](https://github.com/herdrdev/herdr/blob/v0.9.3/src/app/api/plugins/panes.rs),
and [popup lifecycle/tests](https://github.com/herdrdev/herdr/blob/v0.9.3/src/app/popup.rs),
as verified by the owning main session on 2026-10-13. The prior fake-API CLI and
historical navigation checks retain their separately documented scope.
