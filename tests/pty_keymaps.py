"""Isolated protocol, search, error-page and long-binding PTY regressions."""
import errno
import fcntl
import json
import os
import pty
import re
import select
import socket
import struct
import subprocess
import sys
import tempfile
import termios
import threading
import time
from pathlib import Path

sys.dont_write_bytecode = True
from pty_render import expected_search_row, screen
from terminal_screen import Screen, table_state
from terminal_restoration import raw_terminal_restored


def read_until(fd, marker, timeout=3):
    data = bytearray()
    deadline = time.monotonic() + timeout
    while marker not in data:
        remaining = deadline - time.monotonic()
        assert remaining > 0 and select.select([fd], [], [], remaining)[0], (marker, data[-300:])
        chunk = os.read(fd, 65536)
        assert chunk, ("EOF before marker", marker, data[-300:])
        data.extend(chunk)
    return bytes(data)


class DrawReader:
    def __init__(self, fd):
        self.fd = fd
        self.pending = bytearray()
        self.received = 0.0

    def draw(self, deadline):
        # Keep read-ahead with this popup, never with a reusable descriptor number.
        data = self.pending
        begin = self.received if data else None
        while True:
            marker = re.search(rb"\x1b\[\?25[hl]", data)
            if marker:
                end = marker.end()
                raw = bytes(data[:end]).decode("utf-8", "replace")
                self.pending = data[end:]
                return raw, begin, self.received
            remaining = deadline - time.monotonic()
            assert remaining > 0 and select.select([self.fd], [], [], remaining)[0], data[-300:]
            chunk = os.read(self.fd, 65536)
            assert chunk, ("EOF before complete draw", data[-300:])
            self.received = time.monotonic()
            if begin is None:
                begin = self.received
            data.extend(chunk)


def read_frame(reader, expected=None):
    if expected is not None:
        # Replay draws once per key. Wait for the requested state, not an output
        # gap, retaining subsequent frames (notably timed Esc) in the reader.
        data = ""
        deadline = time.monotonic() + 3
        while True:
            raw, _, _ = reader.draw(deadline)
            data += raw
            if expected(data):
                return data
    fd = reader.fd
    data = reader.pending
    reader.pending = bytearray()
    if b"\x1b[?25" not in data:
        data.extend(read_until(fd, b"\x1b[?25"))
    while select.select([fd], [], [], 0.01)[0]:
        chunk = os.read(fd, 65536)
        if not chunk:
            break
        data.extend(chunk)
    return data.decode("utf-8", "replace")


def drain(fd, timeout=0.2):
    data = bytearray()
    while select.select([fd], [], [], timeout)[0]:
        try:
            chunk = os.read(fd, 65536)
            if not chunk:
                break
            data.extend(chunk)
        except OSError as error:
            if error.errno != errno.EIO:
                raise
            break
    return bytes(data)


def read_search_escape(reader, start, query, search_lines):
    # Read complete draws, not output gaps: a pre-Esc Search repaint can arrive
    # late. Read-ahead retains subsequent frames and their receive timestamps.
    while True:
        raw, begin, end = reader.draw(start + 0.22)
        frame_begin, elapsed = begin - start, end - start
        assert raw.startswith("\x1b[H\x1b[J"), ("incomplete frame start", raw)
        lines, wraps, cursor = screen(raw, 80, 15, track_cursor=True)
        assert wraps == 0, lines
        help_search = search_lines[0] == expected_search_row(80, query, "Help")
        if lines[0] == expected_search_row(80, query, "Help" if help_search else "Select") and "Backspace: erase" in lines[-1]:
            assert lines == search_lines, (search_lines, lines)
            assert "Backspace: erase" in lines[-1] and cursor == (True, 10 + len(query), 0), (lines, cursor)
            continue
        assert frame_begin >= 0.075, ("Esc resolved before its deadline", frame_begin, raw)
        assert 0.09 <= elapsed < 0.22, ("Esc transition timing", elapsed, raw)
        assert lines[0] == expected_search_row(80, query or "f to search", "Help" if help_search else "Select", browsing=True), lines
        assert "Backspace: erase" not in lines[-1] and cursor[0] is False, (lines, cursor)
        if help_search:
            assert lines[1:-1] == search_lines[1:-1] and "close keys" in lines[-1], (search_lines, lines)
        assert [line for line in lines if line.startswith("  >")] == [line for line in search_lines if line.startswith("  >")], (search_lines, lines)
        return raw


def expected_source_row(directory, filename, width):
    available = max(0, width - 1)
    if available < len(filename) + 4:
        return filename if len(filename) <= available else filename[:max(0, available - 1)] + ("…" if available else "")
    path = str(directory / filename)
    budget = available - len(filename) - 2
    if len(path) > budget:
        path = path[:budget - 1] + "…"
    return filename + "  " + path


def assert_source_rows(lines, directory, width, height):
    if height <= 2:
        assert not any("/tmp/opencode" in line or ".jsonc" in line for line in lines), lines
        return
    source_rows = {expected_source_row(directory, filename, width) for filename in ("keymaps.jsonc", "status-colors.jsonc", "theme.jsonc")}
    for at, line in enumerate(lines[:-2]):
        if any(token in line for token in ("/tmp/", "opencode", str(directory.name), ".jsonc")):
            assert line in source_rows, f"source repeated within diagnostic: {lines}"
        if line.startswith("ERROR:") and "Popup too small" not in line and at + 1 < height - 2:
            assert lines[at + 1] in source_rows, f"missing source under heading: {lines}"


class Popup:
    def __init__(self, binary, directory, config=None, kitty=False, width=80, height=15, focus_socket=None, probe_input=b"", initial_frame=None, launch_context=None, args=()):
        self.width, self.height = width, height
        keymap = directory / "keymaps.jsonc"
        if config is not None:
            keymap.write_text(config if isinstance(config, str) else json.dumps(config))
        elif keymap.exists():
            keymap.unlink()
        self.master, self.slave = pty.openpty()
        self.output = DrawReader(self.master)
        self.child = None
        env = dict(os.environ, HERDR_BIN_PATH=str(directory / "herdr"), HERDR_PLUGIN_CONFIG_DIR=str(directory), HERDR_CONFIG_PATH=str(directory / "missing"), HERDR_PANE_ID="p-self")
        env.pop("HERDR_SOCKET_PATH", None)
        env.pop("HERDR_PLUGIN_CONTEXT_JSON", None)
        if launch_context is not None:
            env["HERDR_PLUGIN_CONTEXT_JSON"] = launch_context
        if focus_socket:
            env["HERDR_SOCKET_PATH"] = str(focus_socket)
        try:
            fcntl.ioctl(self.slave, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))
            self.saved_termios = termios.tcgetattr(self.slave)
            self.child = subprocess.Popen([binary, *args], stdin=self.slave, stdout=self.slave, stderr=self.slave, env=env)
            query = read_until(self.master, b"\x1b[?u")
            assert b"\x1b[>1u" not in query
            if probe_input:
                os.write(self.master, probe_input)
            if kitty:
                os.write(self.master, b"\x1b[?0u")
            self.initial = read_frame(self.output, expected=initial_frame)
            assert ("\x1b[>1u" in self.initial) == kitty, self.initial
            self.kitty = kitty
        except BaseException:
            self.abort()
            raise

    def send(self, data, expected=None):
        os.write(self.master, data)
        raw = read_frame(self.output, expected=expected)
        lines, wraps = screen(raw, self.width, self.height)
        assert wraps == 0, lines
        return lines

    def finish(self, key, success=True, expect_mouse=None):
        try:
            os.write(self.master, key)
            # A return-to-navigation repaint can fill the PTY queue before exit.
            # Read while waiting so the child can reach its restore and exit.
            tail = self.output.pending
            self.output.pending = bytearray()
            deadline = time.monotonic() + 3
            while self.child.poll() is None:
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    failure = subprocess.TimeoutExpired(self.child.args, 3, output=bytes(tail))
                    failure.add_note(f"kitty={self.kitty} key={key!r} received={len(tail)} tail={tail[-300:]!r} termios={termios.tcgetattr(self.slave)!r}")
                    raise failure
                if select.select([self.master], [], [], min(remaining, 0.01))[0]:
                    tail.extend(os.read(self.master, 65536))
            assert (self.child.returncode == 0) == success
            # Keep the parent slave open until buffered exit output is consumed:
            # Darwin's last slave close flushes the terminal output queue.
            # The writer has exited: collect the queued bytes, not a quiet window.
            tail.extend(drain(self.master, timeout=0))
            assert tail.count(b"\x1b[<u") == int(self.kitty), tail
            assert b"\x1b[?25h" in tail, tail
            if expect_mouse is not None:
                for mode in (1003, 1006):
                    assert tail.count(f"\x1b[?{mode}l".encode()) == int(expect_mouse), tail
                actual = termios.tcgetattr(self.slave)
                assert raw_terminal_restored(self.saved_termios, actual), ("terminal restoration failed (only Darwin canonical added PENDIN is permitted)", self.saved_termios, actual, tail)
        finally:
            self.abort()

    def abort(self):
        try:
            if self.child is not None and self.child.poll() is None:
                self.child.kill()
                self.child.wait()
        finally:
            for name in ("master", "slave"):
                fd = getattr(self, name)
                if fd != -1:
                    setattr(self, name, -1)
                    os.close(fd)


def mouse_report(x, y, button=0, release=False):
    return f"\x1b[<{button};{x + 1};{y + 1}{'m' if release else 'M'}".encode()


def point(lines, text, start=0):
    matches = [(line.index(text), y) for y, line in enumerate(lines) if y >= start and text in line]
    assert len(matches) == 1, (text, lines)
    return matches[0]


def mouse_cases(binary, directory):
    def searching(raw, query, mode="Select", selected=None):
        lines, wraps, cursor = screen(raw, 120, 30, track_cursor=True)
        return (wraps == 0 and lines[0] == expected_search_row(120, query, mode)
                and "Backspace: erase" in lines[-1] and cursor == (True, 10 + len(query), 0)
                and (selected is None or any(line.startswith("  >") and selected in line for line in lines)))

    def selecting(raw, query):
        lines, wraps, cursor = screen(raw, 120, 30, track_cursor=True)
        return (wraps == 0 and lines[0] == expected_search_row(120, query, "Select", browsing=True)
                and "?: keys" in lines[-1] and cursor[0] is False)

    for kitty in (False, True):
        navigation = {"select": {"next_row": ["J"], "previous_row": ["K"]},
                      "help": {"next_category": ["J"], "previous_category": ["K"]},
                      "themes": {"next_theme": ["J"], "previous_theme": ["K"]}}
        popup = Popup(binary, directory, navigation, kitty=kitty, width=120, height=30)
        try:
            assert "\x1b[?1003h\x1b[?1006h" in popup.initial, popup.initial
            current = Screen(rows=30, cols=120)
            current.feed(popup.initial.encode())
            assert table_state(current) == {"mode": "Select", "query": "f to search",
                "selected": (0, "Claude"),
                "panes": ("Claude", "Same", "pane 3", "pane 4", "pane 1", "codex", "pane 2"),
                "capture": True}, table_state(current)
            lines, _ = screen(popup.initial, 120, 30)
            # A visible search bar activates editing, not just an inert highlight.
            lines = popup.send(mouse_report(*point(lines, "Search:")), expected=lambda raw: searching(raw, ""))
            assert lines[0].endswith("MODE: PANES") and "Backspace: erase" in lines[-1], lines
            lines = popup.send(b"pane", expected=lambda raw: searching(raw, "pane", selected="pane 3"))
            for button, selected in [(64, "pane 3"), (65, "pane 3"), (65, "pane 3"), (64, "pane 3")]:
                lines = popup.send(mouse_report(5, 5, button=button),
                                   expected=lambda raw, selected=selected: searching(raw, "pane", selected=selected))
            lines = popup.send(b"\x7f" * 4, expected=lambda raw: searching(raw, ""))
            lines = popup.send(b"codex", expected=lambda raw: searching(raw, "codex"))
            lines = popup.send(mouse_report(*point(lines, "Enter/Esc: panes")), expected=lambda raw: selecting(raw, "codex"))
            assert lines[0].endswith("MODE: PANES ▾"), lines
            # Help remains reachable from the footer; search and execute Reset Search
            # in its actual caller, without synthesizing remapped keyboard keys.
            lines = popup.send(mouse_report(*point(lines, "?: keys")), expected=lambda raw: "Keys — Panes" in screen(raw, 120, 30)[0][1])
            assert "Keys — Panes" in lines[1], lines
            lines = popup.send(mouse_report(*point(lines, "Search:")), expected=lambda raw: searching(raw, "", "Help"))
            lines = popup.send(b"pane", expected=lambda raw: searching(raw, "pane", "Help", "next pane"))
            for button, selected in [(64, "next pane"), (65, "next pane"), (65, "next pane"), (64, "next pane")]:
                lines = popup.send(mouse_report(5, 5, button=button),
                                   expected=lambda raw, selected=selected: searching(raw, "pane", "Help", selected))
            lines = popup.send(b"\x7f" * 4, expected=lambda raw: searching(raw, "", "Help"))
            lines = popup.send(b"choose theme", expected=lambda raw: searching(raw, "choose theme", "Help"))
            lines = popup.send(mouse_report(*point(lines, "Enter/Esc: return to keys")), expected=lambda raw: "Enter: run" in screen(raw, 120, 30)[0][-1])
            at = point(lines, "choose theme", start=3)
            lines = popup.send(mouse_report(*at, button=35), expected=lambda raw: any(line.startswith("  >") and "choose theme" in line for line in screen(raw, 120, 30)[0]))
            assert "Keys — Panes" in lines[1] and any(line.startswith("  >") and "choose theme" in line for line in lines), lines
            lines = popup.send(mouse_report(*at), expected=lambda raw: True)
            assert lines[0].startswith("  Themes"), lines
            lines = popup.send(mouse_report(*point(lines, "keys")), expected=lambda raw: True)
            assert "Keys — Themes" in lines[1], lines
            at = point(lines, "next theme", start=3)
            lines = popup.send(mouse_report(*at, button=35), expected=lambda raw: True)
            assert "Keys — Themes" in lines[1], lines
            lines = popup.send(mouse_report(*at), expected=lambda raw: True)
            assert "preview: catppuccin" in lines[0], lines
            lines = popup.send(mouse_report(*point(lines, "Space: preview")), expected=lambda raw: True)
            assert any("Agent/Pane Name" in line for line in lines), lines
            lines = popup.send(mouse_report(*point(lines, "Search:")), expected=lambda raw: searching(raw, "codex", "Themes"))
            assert "Enter/Esc: preview" in lines[-1], lines
            assert lines[0] == expected_search_row(120, "codex", "Themes"), lines
            lines = popup.send(b"\x7f" * 5 + b"pane", expected=lambda raw: searching(raw, "pane", "Themes", "pane 3"))
            for button, selected in [(64, "pane 3"), (65, "pane 3")]:
                lines = popup.send(mouse_report(5, 5, button=button),
                                   expected=lambda raw, selected=selected: searching(raw, "pane", "Themes", selected))
            lines = popup.send(b"\x7f" * 4 + b"codex", expected=lambda raw: searching(raw, "codex", "Themes", "codex"))
            lines = popup.send(b"\r", expected=lambda raw: "Space: back to list" in "\n".join(screen(raw, 120, 30)[0][-2:]))
            assert any("Agent/Pane Name" in line for line in lines), lines
            lines = popup.send(mouse_report(*point(lines, "Space: back to list")), expected=lambda raw: True)
            at = point(lines, "terminal", start=1)
            lines = popup.send(mouse_report(*at, button=35), expected=lambda raw: "preview: terminal" in screen(raw, 120, 30)[0][0])
            assert not (directory / "theme.jsonc").exists(), "hover must not save"
            lines = popup.send(mouse_report(*at), expected=lambda raw: selecting(raw, "codex"))
            assert lines[0].endswith("MODE: PANES ▾"), lines
            assert json.loads((directory / "theme.jsonc").read_text())["theme"] == "terminal"
            # Keyboard Help Enter follows the same origin/action path.
            lines = popup.send(b"?", expected=lambda raw: True)
            lines = popup.send(mouse_report(*point(lines, "Search:")), expected=lambda raw: searching(raw, "", "Help"))
            lines = popup.send(b"reset search", expected=lambda raw: searching(raw, "reset search", "Help"))
            lines = popup.send(b"\r", expected=lambda raw: "Enter: run" in screen(raw, 120, 30)[0][-1])
            lines = popup.send(b"\r", expected=lambda raw: selecting(raw, "f to search"))
            assert "Search: f to search" in lines[0], lines
            before = [line for line in lines if line.startswith("  >")]
            lines = popup.send(mouse_report(5, 5, button=65), expected=lambda raw: True)
            assert [line for line in lines if line.startswith("  >")] == before, lines
            popup.finish(mouse_report(*point(lines, "Esc: exit")), expect_mouse=True)
        finally:
            popup.abort()
        (directory / "theme.jsonc").unlink()
        # Extend the compact fixture to overflow both navigation and search.
        # Scroll the highlighted first pane off screen without moving its ID.
        fixture = Path(__file__).parent.resolve() / "fixtures/topology.json"
        snapshot = json.loads(fixture.read_text())
        for n in range(3):
            snapshot["result"]["snapshot"]["panes"].append({
                "pane_id": f"scroll-extra-{n}", "terminal_id": f"scroll-extra-{n}",
                "workspace_id": "w2", "tab_id": "t2", "focused": False,
                "agent_status": "idle", "revision": 0, "label": f"extra pane {n}"})
        scroll_fixture = directory / "scroll-topology.json"
        scroll_fixture.write_text(json.dumps(snapshot))
        fake = directory / "herdr"
        original = fake.read_text()
        fake.write_text(original.replace(str(fixture), str(scroll_fixture)))
        popup = Popup(binary, directory, kitty=kitty)
        try:
            initial, _ = screen(popup.initial, 80, 15)
            assert any(line.startswith("  >") and "Claude" in line for line in initial), initial
            bottom = popup.send(mouse_report(5, 5, button=65), expected=lambda raw: True)
            assert bottom != initial and not any(line.startswith("  >") for line in bottom), bottom
            assert any("pane 2" in line for line in bottom), bottom
            for _ in range(10):
                bottom = popup.send(mouse_report(5, 5, button=65), expected=lambda raw: True)
            assert popup.send(mouse_report(5, 5, button=65), expected=lambda raw: True) == bottom
            for _ in range(10):
                lines = popup.send(mouse_report(5, 5, button=64), expected=lambda raw: True)
            assert lines == initial, lines
            assert popup.send(mouse_report(5, 5, button=64), expected=lambda raw: True) == initial
            # Empty search preserves all rows, with its editing cursor fixed.
            popup.send(b"f", expected=lambda raw: screen(raw, 80, 15, track_cursor=True)[2] == (True, 10, 0))
            def scrolled_search(raw):
                lines, wraps, cursor = screen(raw, 80, 15, track_cursor=True)
                return (wraps == 0 and cursor == (True, 10, 0)
                        and lines[0] == expected_search_row(80, "", "Select")
                        and not any(line.startswith("  >") for line in lines))
            lines = popup.send(mouse_report(5, 5, button=65), expected=scrolled_search)
            # Hover now targets the first *visible* pane, not the off-screen Claude.
            at = (4, 4)
            assert "Same" in lines[at[1]], lines
            lines = popup.send(mouse_report(*at, button=35), expected=lambda raw: any(line.startswith("  >") and "Same" in line for line in screen(raw, 80, 15)[0]))
            assert popup.child.poll() is None, "scroll/hover must not focus a Herdr pane"
            popup.send(b"\r", expected=lambda raw: "?: keys" in screen(raw, 80, 15)[0][-1])
            lines = popup.send(b"k", expected=lambda raw: any(line.startswith("  >") and "Claude" in line for line in screen(raw, 80, 15)[0]))
            assert lines == initial, lines
            popup.finish(b"q", expect_mouse=True)
        finally:
            popup.abort()
            fake.write_text(original)
        popup = Popup(binary, directory, {"mouse_enabled": False}, kitty=kitty)
        try:
            assert all(f"\x1b[?{mode}h" not in popup.initial for mode in (1000, 1003, 1006))
            initial, _ = screen(popup.initial, 80, 15)
            assert popup.send(mouse_report(4, 0), expected=lambda raw: True) == initial
            assert popup.send(mouse_report(5, 5, button=65), expected=lambda raw: True) == initial
            assert popup.send(mouse_report(4, 5, button=35), expected=lambda raw: True) == initial
            assert popup.send(b"j", expected=lambda raw: True) != initial
            popup.finish(b"q", expect_mouse=False)
        finally:
            popup.abort()
    # Hover then single-click a filtered pane; verify the stable-ID IPC request.
    address = directory / "mouse-focus.sock"
    listener = socket.socket(socket.AF_UNIX)
    listener.bind(str(address))
    listener.listen()
    listener.settimeout(3)
    requests, errors = [], []
    def reply():
        try:
            connection, _ = listener.accept()
            with connection:
                requests.append(json.loads(connection.makefile("rb").readline()))
                connection.sendall(b'{"id":"crossroads-focus","result":{"type":"pane_info","pane":{"pane_id":"p-other","focused":true}}}\n')
        except Exception as error:
            errors.append(error)
    worker = threading.Thread(target=reply)
    worker.start()
    popup = None
    try:
        popup = Popup(binary, directory, focus_socket=address)
        lines = popup.send(mouse_report(4, 0), expected=lambda raw: True)
        lines = popup.send(b"codex", expected=lambda raw: screen(raw, 80, 15, track_cursor=True)[2] == (True, 15, 0) and screen(raw, 80, 15)[0][0] == expected_search_row(80, "codex", "Select"))
        at = point(lines, "codex", start=3)
        lines = popup.send(mouse_report(*at, button=35), expected=lambda raw: True)
        assert popup.child.poll() is None, "hover must not focus a Herdr pane"
        popup.finish(mouse_report(*at), expect_mouse=True)
        worker.join(timeout=3)
        assert not worker.is_alive() and not errors, errors
        assert len(requests) == 1 and requests[0]["method"] == "pane.focus" and requests[0]["params"] == {"pane_id": "p-other"}, requests
    finally:
        if popup:
            popup.abort()
        listener.close()
        worker.join(timeout=3)
    startup_failure_case(binary, directory)
    print("Mouse PTY: classic/Kitty search/help/actions/themes/wheel/focus/opt-out/terminal restoration passed")


def startup_failure_case(binary, directory):
    master, slave = pty.openpty()
    child = None
    try:
        saved = termios.tcgetattr(slave)
        env = dict(os.environ, HERDR_BIN_PATH=str(directory / "missing-herdr"), HERDR_PLUGIN_CONFIG_DIR=str(directory), HERDR_CONFIG_PATH=str(directory / "missing"))
        env.pop("HERDR_SOCKET_PATH", None)
        child = subprocess.Popen([binary], stdin=slave, stdout=slave, stderr=slave, env=env)
        assert child.wait(timeout=3) != 0, "missing CLI must fail startup"
        after_wait = termios.tcgetattr(slave) if sys.platform == "darwin" else None
        raw = drain(master, timeout=0)
        if sys.platform == "darwin":
            after_drain = termios.tcgetattr(slave)
            # Read-only observations after exit; do not wait for a raw sample or
            # touch the input queue to normalize the kernel's pending state.
            print(f"Darwin missing-CLI terminal: before_app={saved!r} raw_state=unobserved "
                  f"after_wait={after_wait!r} after_drain={after_drain!r}",
                  file=sys.stderr, flush=True)
        for mode in (1003, 1006):
            assert raw.count(f"\x1b[?{mode}h".encode()) == 1 and raw.count(f"\x1b[?{mode}l".encode()) == 1, raw
        actual = termios.tcgetattr(slave)
        assert raw_terminal_restored(saved, actual), ("terminal restoration failed (only Darwin canonical added PENDIN is permitted)", saved, actual, raw)
    finally:
        if child is not None and child.poll() is None:
            child.kill()
            child.wait()
        os.close(master)
        os.close(slave)


def frame_reader_cases():
    navigation = b"\x1b[H\x1b[J  Select: pane 3\x1b[?25l"
    search = b"\x1b[H\x1b[J  Search: codex\r\nBackspace: erase\x1b[?25h"
    escaped = b"\x1b[H\x1b[J  Search: codex\r\nNavigation\x1b[?25l"
    for coalesced in [False, True]:
        reader, writer = socket.socketpair()
        output = DrawReader(reader.fileno())
        replay = threading.Event()
        def emit():
            if coalesced:
                writer.sendall(navigation + search + escaped)
            else:
                writer.sendall(navigation)
                assert replay.wait(3), "reader did not observe the intermediate frame"
                writer.sendall(search + escaped)
        worker = threading.Thread(target=emit)
        worker.start()
        try:
            def searching(raw):
                if raw.endswith(navigation.decode()):
                    replay.set()
                return raw.endswith(search.decode())
            raw = read_frame(output, expected=searching)
            assert raw == (navigation + search).decode(), raw
            raw = read_frame(output, expected=lambda raw: raw.endswith(escaped.decode()))
            assert raw == escaped.decode(), raw
        finally:
            replay.set()
            worker.join(timeout=3)
            reader.close()
            writer.close()
        assert not worker.is_alive()


def main(binary):
    frame_reader_cases()
    with tempfile.TemporaryDirectory(dir="/tmp/opencode", prefix="crossroads-keys-") as temporary:
        directory = Path(temporary)
        fixture = Path(__file__).parent.resolve() / "fixtures/topology.json"
        fake = directory / "herdr"
        fake.write_text(f"#!/bin/sh\nif [ \"$*\" = 'pane list' ]; then exit 9; fi\nif [ \"$*\" = 'api snapshot' ]; then cat '{fixture}'; else echo '{{\"result\":{{\"type\":\"worktree_list\",\"worktrees\":[]}}}}'; fi\n")
        fake.chmod(0o700)
        input_protocol_cases(binary, directory)
        if "--input-protocol" in sys.argv[2:]:
            print("Input protocol PTY: repeated Esc, delayed Esc/q, Alt+q, late Kitty reply, buffered probe input passed")
            return
        mouse_cases(binary, directory)
        agent_cases(binary, directory)
        agent_reconnect_case(binary, directory)
        binding_policy_cases(binary, directory)
        themes_help_cases(binary, directory)
        error_block_cases(binary, directory)
        long_source_block_cases(binary, directory)
        popup = None
        try:
            for kitty in [False, True]:
                popup = Popup(binary, directory, kitty=kitty)
                for help_search in [False, True]:
                    if help_search:
                        popup.send(b"?", expected=lambda raw: True)
                    for action in (b"f", b"x"):
                        lines = popup.send(action, expected=lambda raw: True)
                    assert lines[0] == expected_search_row(80, "x", "Help" if help_search else "Select") and "Backspace: erase" in lines[-1], lines
                    searching = lines
                    start = time.monotonic()
                    lines = popup.send(b"\x1bx", expected=lambda raw: screen(raw, 80, 15)[0] == searching)
                    elapsed = time.monotonic() - start
                    assert elapsed < 0.095, ("complete Alt input must not wait for Esc timeout", elapsed)
                    assert lines[0] == expected_search_row(80, "x", "Help" if help_search else "Select") and "Backspace: erase" in lines[-1], lines
                    keys = b"\n\x08\t" if not kitty else b"\x1b[106;5u\x1b[104;5u\x1b[105;5u\x1b[109;5u"
                    os.write(popup.master, keys)
                    raw = read_frame(popup.output) + drain(popup.master).decode("utf-8", "replace")
                    lines, wraps = screen(raw, 80, 15)
                    assert wraps == 0 and lines[0] == expected_search_row(80, "x", "Help" if help_search else "Select") and "Backspace: erase" in lines[-1], lines
                    lines = popup.send(b"\x7f", expected=lambda raw: True)
                    assert lines[0] == expected_search_row(80, "", "Help" if help_search else "Select") and "Backspace: erase" in lines[-1], lines
                    # Raw Esc has a fixed 100ms ambiguity deadline in either mode.
                    start = time.monotonic()
                    os.write(popup.master, b"\x1b")
                    read_search_escape(popup.output, start, "", lines)
                    if help_search:
                        popup.send(b"q")
                popup.finish(b"q")

            config = {"select": {"close": ["Ctrl+i"], "next_row": ["Ctrl+m"], "open_help": ["Alt+x"]}}
            popup = Popup(binary, directory, config, width=35, height=7)
            assert "ERROR: Popup too small" in popup.initial and "minimum content" not in popup.initial
            combined = popup.initial
            for _ in range(30):
                combined += "\n".join(popup.send(b"\x1b[B"))
            assert "Ctrl/Alt bindings are not allowed" in " ".join(combined.split()) and "Ctrl+i" in combined, combined
            popup.finish(b"\r")

            config = {"select": {f"unknown-{i}": ["F1"] for i in range(25)}}
            config["select"].update({"focus_pane": ["j", "Down"], "open_search": ["k", "Up"]})
            popup = Popup(binary, directory, config, width=42, height=8, kitty=True)
            assert "ERROR: Popup too small" in popup.initial and "minimum content" not in popup.initial
            first, _ = screen(popup.initial, 42, 8)
            assert_source_rows(first, directory, 42, 8)
            down = popup.send(b"j")
            assert down != first, (first, down)
            assert popup.send(b"k") == first
            assert popup.send(b"\x1b[B") == down
            for modified in (b"\x1b[106;5u", b"\x1b[106;3u", b"\x1b[107;5u", b"\x1b[107;3u"):
                assert popup.send(modified) == down
            assert popup.send(b"\x1b[A") == first
            combined = ""
            for _ in range(150):
                combined += "\n".join(popup.send(b"\x1b[B"))
            assert "unknown-24" in combined, combined
            popup.finish(b"q")

            # Oversized lists are rejected before dedup/display, rather than paged.
            long_keys = [f"Ctrl+{c}" for c in "abcdefghjkl nopqrstuvwxyz".replace(" ", "")] + [f"Alt+{c}" for c in "abcdefghijklmnopqrstuvwxyz"]
            popup = Popup(binary, directory, {"select": {"next_row": long_keys}}, kitty=True)
            assert popup.initial.count("Maximum 2 keybinds per action - select mode") == 1 and "Context |" not in popup.initial and "next_row" in popup.initial, popup.initial
            assert "ERROR: Maximum 2 keybinds per action - select mode" in popup.initial, popup.initial
            assert_source_rows(screen(popup.initial, 80, 15)[0], directory, 80, 15)
            assert "Agent/Pane Name" not in popup.initial, popup.initial
            popup.finish(b"q")

            for mixed in (False, True):
                config = {"select": {"next_row": ["J"] * 3, "previous_row": ["K"] * 3}, "help": {"next_category": ["A", "B", "C"]}}
                if mixed:
                    config["select"].update({"next_tab": ["F1", "q"], "broken": None})
                popup = Popup(binary, directory, config, kitty=True)
                assert popup.initial.count("Maximum 2 keybinds per action - ") == 2, popup.initial
                initial_lines, _ = screen(popup.initial, 80, 15)
                assert "ERROR: Maximum 2 keybinds per action - select mode" in initial_lines and "ERROR: Maximum 2 keybinds per action - help mode" in initial_lines, initial_lines
                assert "Context |" not in popup.initial, popup.initial
                for row in ("next_row", "previous_row", "next_category"):
                    assert row in popup.initial, popup.initial
                assert "Other diagnostics" not in popup.initial, popup.initial
                assert_source_rows(initial_lines, directory, 80, 15)
                combined = popup.initial
                for _ in range(40):
                    combined += "\n".join(popup.send(b"\x1b[B"))
                if mixed:
                    # Diagnostic rows may wrap; preserve words and owner order.
                    normalized = " ".join(combined.split())
                    for diagnostic in ("ERROR: Unknown keymap keys - select mode", "unknown key", "broken:", "next_tab, close"):
                        assert diagnostic in normalized, combined
                assert_source_rows(popup.send(b"k"), directory, 80, 15)
                popup.finish(b"\r")

            config = {"select": {"next_row": ["J"] * 3, "previous_row": ["K"] * 3}}
            config["select"].update({f"unknown-{i}": ["F1"] for i in range(10)})
            config["select"].update({"focus_pane": ["j", "Down"], "open_search": ["k", "Up"]})
            for width, height in ((35, 7), (10, 3), (40, 2), (40, 1)):
                popup = Popup(binary, directory, config, width=width, height=height, kitty=True)
                assert "ERROR" in popup.initial, popup.initial
                assert "\x1b[1m\x1b[38;2;243;139;168mERROR" in popup.initial, popup.initial
                assert "\x1b[22m\x1b[38;2;205;214;244m" in popup.initial, popup.initial
                assert "minimum content" not in popup.initial, popup.initial
                if height <= 2:
                    assert f"need 80x15; actual {width}x{height}." in popup.initial, popup.initial
                elif height > 3:
                    assert "ERROR: Popup too small" in popup.initial, popup.initial
                else:
                    assert "need" in "".join(popup.send(b"j")), popup.initial
                    popup.send(b"k")
                assert_source_rows(screen(popup.initial, width, height)[0], directory, width, height)
                if height <= 3:
                    assert "Context" not in popup.initial, popup.initial
                first, _ = screen(popup.initial, width, height)
                down = popup.send(b"j")
                assert down != first, (width, height, first, down)
                assert popup.send(b"k") == first
                assert popup.send(b"\x1b[B") == down
                assert popup.send(b"\x1b[A") == first
                popup.finish(b"q")

            # Focus failure unwinds our push as well as restoring raw terminal state.
            address = directory / "focus.sock"
            listener = socket.socket(socket.AF_UNIX)
            listener.bind(str(address))
            listener.listen()
            request = []
            def reply():
                connection, _ = listener.accept()
                with connection:
                    request.append(json.loads(connection.makefile("rb").readline()))
                    connection.sendall(b'{"id":"wrong","result":{}}\n')
            worker = threading.Thread(target=reply)
            worker.start()
            popup = Popup(binary, directory, {"select": {"next_row": ["J"], "focus_pane": ["F"]}}, kitty=True, focus_socket=address)
            initial, _ = screen(popup.initial, 80, 15)
            for modified in (b"\x1b[106;5u", b"\x1b[102;5u", b"\x1b[109;5u", b"\x1b[1;5B"):
                assert popup.send(modified) == initial, "modified input must not move or focus"
                assert not request and popup.child.poll() is None
            lines = popup.send(b"J")
            assert any(line.startswith("  >") and "Claude" not in line for line in lines), lines
            popup.finish(b"F", success=False, expect_mouse=True)
            worker.join(timeout=3)
            listener.close()
            assert request and request[0]["method"] == "pane.focus" and request[0]["params"]["pane_id"] == "p-a", request
        finally:
            if popup:
                popup.abort()
    print("Keymaps PTY: classic/Kitty, searches, Esc/Alt timing, oversized-list errors, cleanup passed")


def agent_cases(binary, directory):
    def table(mode, query="f to search", selected=None, searching=False, status="all"):
        def expected(raw):
            lines, wraps, cursor = screen(raw, 120, 30, track_cursor=True)
            return (wraps == 0 and lines[0] == expected_search_row(120, query, mode, status, browsing=not searching)
                    and cursor[0] == searching
                    and (selected is None or any(line.startswith("  >") and selected in line for line in lines)))
        return expected

    for kitty in (False, True):
        for remapped in (False, True):
            agent, select_key, reset = (b"A", b"S", b"R") if remapped else (b"a", b"s", b"r")
            config = ({"select": {"open_agent": ["A"], "reset_search": ["R"]},
                       "agent": {"open_select": ["S", "V"], "reset_search": ["R"], "next_row": ["J"], "filter_idle": ["I"]}}
                      if remapped else None)
            popup = Popup(binary, directory, config, kitty=kitty, width=120, height=30,
                          launch_context='{"focused_pane_id":"p-a"}')
            try:
                # A nonagent launch selection falls back to the first agent, not
                # a separate per-view remembered cursor. No transition focuses.
                lines = popup.send(agent, expected=table("Agent", selected="Claude"))
                assert sum(line.startswith(("  >", "    ")) and any(name in line for name in ("Claude", "codex")) for line in lines) == 2, lines
                assert not any("pane 3" in line or "pane 4" in line for line in lines), lines
                footer = "\n".join(lines[-3:])
                assert f"{select_key.decode()}: panes" in footer, lines
                assert ("b/I/d/w/u/a: Filter" if remapped else "b/i/d/w/u/a: Filter") in footer, lines
                assert not any(hint in footer for hint in ("↑tab", "↓tab", "↓ws", "↑ws")), lines
                for jump in (b"h", b"l", b"\x1b[D", b"\x1b[C", b"\t", b"\x1b[Z"):
                    assert popup.send(jump, expected=table("Agent")) == lines, jump
                idle = b"I" if remapped else b"i"
                lines = popup.send(idle, expected=table("Agent", selected="codex", status="idle"))
                assert not any("Claude" in line for line in lines), lines
                popup.send(b"f", expected=table("Agent", "", searching=True, status="idle"))
                popup.send(b"ab dwiur", expected=table("Agent", "ab dwiur", searching=True, status="idle"))
                popup.send(b"\r", expected=table("Agent", "ab dwiur", status="idle"))
                popup.send(reset, expected=table("Agent", selected="codex", status="idle"))
                popup.send(b"w", expected=table("Agent", selected="Claude", status="working"))
                lines = popup.send(b"d", expected=table("Agent", status="done"))
                assert "No matching agent panes" in "\n".join(lines) and "a: all statuses" in "\n".join(lines), lines
                popup.send(b"a", expected=table("Agent", selected="Claude"))
                if remapped:
                    lines = popup.send(b"i", expected=table("Agent", selected="Claude"))
                    assert popup.send(b"s", expected=table("Agent")) == lines
                    assert popup.send(b"j", expected=table("Agent")) == lines
                popup.send(b"J" if remapped else b"j", expected=table("Agent", selected="codex"))
                lines = popup.send(select_key, expected=table("Select", selected="codex"))
                assert any("pane 3" in line for line in lines), lines
                popup.send(agent, expected=table("Agent", selected="codex"))
                popup.send(b"f", expected=table("Agent", "", searching=True))
                popup.send(b"asr", expected=table("Agent", "asr", searching=True))
                popup.send(b"\r", expected=table("Agent", "asr"))
                lines = popup.send(b"\r", expected=table("Agent", "asr"))
                assert "No matching agent panes" in "\n".join(lines) and popup.child.poll() is None, lines
                popup.send(select_key, expected=table("Select", "asr"))
                popup.send(reset, expected=table("Select", selected="Claude"))
                popup.send(b"f", expected=table("Select", "", searching=True))
                popup.send(b"cdx", expected=table("Select", "cdx", "codex", True))
                popup.send(b"\r", expected=table("Select", "cdx", "codex"))
                before = popup.send(agent, expected=table("Agent", "cdx", "codex"))
                help_lines = popup.send(b"?", expected=lambda raw: "Keys — Agents" in screen(raw, 120, 30)[0][1])
                assert not any(block in "\n".join(help_lines) for block in
                               ("next tab", "previous tab", "next workspace", "previous workspace")), help_lines
                popup.send(b"f")
                lines = popup.send(b"switch to Panes", expected=lambda raw: "switch to Panes" in "\n".join(screen(raw, 120, 30)[0][3:-2]))
                assert ("S/V" if remapped else "s") in "\n".join(lines[3:-2]), lines
                popup.send(b"\r")
                popup.send(b"\r", expected=table("Select", "cdx", "codex"))
                assert popup.send(agent, expected=table("Agent", "cdx", "codex")) == before
                popup.send(b"t")
                lines = popup.send(b" ")
                assert lines[1] == expected_search_row(120, "cdx", "Themes"), lines
                assert any("codex" in line for line in lines) and not any("Claude" in line for line in lines), lines
                popup.send(b"?", expected=lambda raw: "Keys — Themes" in screen(raw, 120, 30)[0][1])
                popup.send(b"q")
                assert popup.send(b"q", expected=table("Agent", "cdx", "codex")) == before
                assert not (directory / "theme.jsonc").exists(), "cancel/help must not save"
                popup.finish(b"q", expect_mouse=True)
            finally:
                popup.abort()

        for launch, selected in (("p-other", "codex"), ("p-a", "Claude"), ("absent", "Claude")):
            popup = Popup(binary, directory, kitty=kitty, width=120, height=30, args=("--agent",),
                          launch_context=json.dumps({"focused_pane_id": launch}))
            try:
                assert table("Agent", selected=selected)(popup.initial), popup.initial
                popup.finish(b"q", expect_mouse=True)
            finally:
                popup.abort()
    print("Agent PTY: direct starts, classic/Kitty, remaps, shared search/reset, selection, Help and Themes return passed")


def agent_reconnect_case(binary, directory):
    fixture = Path(__file__).parent.resolve() / "fixtures/topology.json"
    snapshot = json.loads(fixture.read_text())
    next(pane for pane in snapshot["result"]["snapshot"]["panes"]
         if pane["pane_id"] == "p-second-tab").update(agent="Aider", agent_status="blocked")
    snapshot_path = directory / "agent-reconnect.json"
    snapshot_path.write_text(json.dumps(snapshot))
    fake = directory / "herdr"
    original = fake.read_text()
    fake.write_text(f"#!/bin/sh\nif [ \"$*\" = 'pane list' ]; then echo '{{\"result\":{{\"type\":\"pane_list\",\"panes\":[{{\"pane_id\":\"p-b\"}}]}}}}'; elif [ \"$*\" = 'api snapshot' ]; then cat '{snapshot_path}'; else echo '{{\"result\":{{\"type\":\"worktree_list\",\"worktrees\":[]}}}}'; fi\n")
    address = directory / "agent-status.sock"
    listener = socket.socket(socket.AF_UNIX)
    listener.bind(str(address))
    listener.listen()
    listener.settimeout(3)
    update, reconnect, stop = threading.Event(), threading.Event(), threading.Event()
    requests, errors = [], []

    def serve():
        try:
            for attempt in range(2):
                connection, _ = listener.accept()
                with connection:
                    connection.settimeout(3)
                    requests.append(json.loads(connection.makefile("rb").readline()))
                    connection.sendall(b'{"id":"crossroads-status","result":{"type":"subscription_started"}}\n')
                    if attempt == 0:
                        assert update.wait(3), "status update was not requested"
                    status = "blocked" if attempt == 0 else "done"
                    event = (json.dumps({"event": "pane.agent_status_changed", "data": {
                        "pane_id": "p-b", "workspace_id": "w1", "agent_status": status}}) + "\n").encode()
                    if attempt == 0:
                        event += (json.dumps({"event": "pane.agent_status_changed", "data": {
                            "pane_id": "p-second-tab", "workspace_id": "w1", "agent_status": "blocked"}}) + "\n").encode()
                    connection.sendall(event * 2)  # Duplicate transitions must not reorder cards.
                    assert (reconnect if attempt == 0 else stop).wait(3), "status test did not advance"
        except Exception as error:
            errors.append(error)

    worker = threading.Thread(target=serve)
    worker.start()
    popup = None
    try:
        popup = Popup(binary, directory, width=120, height=30, args=("--agent",), focus_socket=address)
        initial, _ = screen(popup.initial, 120, 30)
        assert any("Claude" in line and "working" in line for line in initial), initial
        assert next(i for i, line in enumerate(initial) if "Aider" in line) < next(i for i, line in enumerate(initial) if "Claude" in line), initial
        # Select preserves topology order, while live changes are still tracked.
        popup.send(b"s", expected=lambda raw: "Agent/Pane Name" in raw)
        update.set()
        raw = read_frame(popup.output, expected=lambda raw: any("Claude" in line and "blocked" in line for line in screen(raw, 120, 30)[0]))
        assert "MODE: PANES" in raw, raw
        lines, _ = screen(raw, 120, 30)
        assert next(i for i, line in enumerate(lines) if "Claude" in line) < next(i for i, line in enumerate(lines) if "Aider" in line), lines
        lines = popup.send(b"a", expected=lambda raw: "MODE: AGENTS" in raw)
        assert next(i for i, line in enumerate(lines) if "Aider" in line) < next(i for i, line in enumerate(lines) if "Claude" in line), lines
        assert any(line.startswith("  >") and "Claude" in line for line in lines), lines
        # The new snapshot removes codex and detects an agent on an existing
        # nonagent pane. Only surviving opening members belong to Agent.
        topology = snapshot["result"]["snapshot"]
        topology["panes"] = [pane for pane in topology["panes"] if pane["pane_id"] != "p-other"]
        next(pane for pane in topology["panes"] if pane["pane_id"] == "p-a")["agent"] = "New agent"
        next(pane for pane in topology["panes"] if pane["pane_id"] == "p-a")["agent_status"] = "idle"
        snapshot_path.write_text(json.dumps(snapshot))
        reconnect.set()
        raw = read_frame(popup.output, expected=lambda raw: any("Claude" in line and "done" in line for line in screen(raw, 120, 30)[0]))
        lines, _ = screen(raw, 120, 30)
        assert not any("codex" in line or "New agent" in line for line in lines), lines
        assert any(line.startswith("  >") and "Claude" in line for line in lines), lines
        assert next(i for i, line in enumerate(lines) if "Aider" in line) < next(i for i, line in enumerate(lines) if "Claude" in line), lines
        lines = popup.send(b"s", expected=lambda raw: "New agent" in "\n".join(screen(raw, 120, 30)[0]))
        assert lines[0] == expected_search_row(120, "f to search", "Select", browsing=True), lines
        popup.finish(b"q", expect_mouse=True)
    finally:
        update.set()
        reconnect.set()
        stop.set()
        if popup:
            popup.abort()
        listener.close()
        worker.join(timeout=3)
        fake.write_text(original)
    assert not worker.is_alive() and not errors, errors
    assert len(requests) == 2 and all(request["method"] == "events.subscribe" for request in requests), requests
    print("Agent PTY: live status, disconnect/reconnect, queued status and fixed opening membership passed")


def binding_policy_cases(binary, directory):
    for kitty in (False, True):
        for context, action in (("select", "focus_pane"), ("agent", "focus_pane"), ("help", "close"), ("themes", "save")):
            popup = Popup(binary, directory, {context: {action: ["Enter"]}}, kitty=kitty, width=160, height=24)
            try:
                lines, _ = screen(popup.initial, 160, 24)
                heading = f"ERROR: Unsupported keymap keys - {context} mode"
                at = lines.index(heading)
                assert lines[at + 1] == expected_source_row(directory, "keymaps.jsonc", 160), lines
                assert f"{action}: Enter is reserved; custom Enter bindings are not allowed" in lines, lines
                assert "Agent/Pane Name" not in popup.initial, lines
                popup.finish(b"q", expect_mouse=True)
            finally:
                popup.abort()
        for context, action in (("select", "next_row"), ("agent", "next_row"), ("help", "next_category"), ("themes", "next_theme")):
            for keys in (["Ctrl+j", "Alt+x"], ["Ctrl+i", "Ctrl+m"], ["Ctrl+Up", "Alt+Down"], ["Ctrl+Left", "Alt+Right"]):
                popup = Popup(binary, directory, {context: {action: keys}}, kitty=kitty, width=160, height=24)
                try:
                    lines, wraps = screen(popup.initial, 160, 24)
                    assert wraps == 0 and "Agent/Pane Name" not in popup.initial, lines
                    heading = f"ERROR: Unsupported keymap keys - {context} mode"
                    at = lines.index(heading)
                    assert lines[at + 1] == expected_source_row(directory, "keymaps.jsonc", 160), lines
                    for key in keys:
                        assert f'{action}: "{key}": Ctrl/Alt bindings are not allowed' in lines, lines
                    assert not any(f"{context}." in line for line in lines), lines
                    first = lines
                    assert popup.send(b"\x1b[109;5u") == first
                    assert popup.child.poll() is None
                    popup.finish(b"q")
                finally:
                    popup.abort()
        for keys, label in ((["/"], "/"), (["/", "s"], "'/'/s"), (["s", "/"], "s/'/'"), (["|"], "'|'")):
            popup = Popup(binary, directory, {"select": {"open_search": keys}, "help": {"open_search": keys}}, kitty=kitty, width=160, height=24)
            try:
                lines, _ = screen(popup.initial, 160, 24)
                assert lines[0] == expected_search_row(160, f"{label} to search", "Select", browsing=True), lines
                lines = popup.send(b"?")
                assert lines[0] == expected_search_row(160, f"{label} to search", "Help"), lines
                assert lines[1] == "  Keys — Panes", lines
                assert any(line.split() == [label, "search"] for line in lines), lines
                popup.send(keys[0].encode())
                lines = popup.send(label.encode())
                assert any("search" in line and label in line for line in lines[3:-2]), lines
                popup.send(b"\r")
                popup.send(b"q")
                popup.finish(b"q")
            finally:
                popup.abort()
        # Raw HT and CR retain their byte identities even after chord rejection.
        popup = Popup(binary, directory, kitty=kitty)
        try:
            lines = popup.send(b"\t")
            assert any(line.startswith("  >") and "codex" in line for line in lines), lines
            popup.send(b"fx")
            lines = popup.send(b"\r")
            assert lines[0] == expected_search_row(80, "x", "Select", browsing=True) and "Backspace: erase" not in lines[-1], lines
            popup.finish(b"q")
        finally:
            popup.abort()


def themes_help_cases(binary, directory):
    theme = directory / "theme.jsonc"
    saved = '{"theme":"dracula"}'
    theme.write_text(saved)
    address = directory / "themes-help-focus.sock"
    try:
        with socket.socket(socket.AF_UNIX) as listener:
            listener.bind(str(address))
            listener.listen()
            listener.setblocking(False)
            for width, height in ((80, 15), (142, 30)):
                popup = Popup(binary, directory, width=width, height=height, focus_socket=address)
                try:
                    popup.send(b"fSame")
                    popup.send(b"\r")
                    select_before = popup.send(b"j")
                    assert select_before[0] == expected_search_row(width, "Same", "Select", browsing=True), select_before
                    assert any(line.startswith("  >") and line.endswith("Same") for line in select_before), select_before
                    popup.send(b"t")
                    for preview in (False, True):
                        # Change the pending cursor without saving the prior choice.
                        before = popup.send(b"j")
                        if preview:
                            before = popup.send(b" ")
                            assert before[1] == expected_search_row(width, "Same", "Themes"), before
                            assert any("Agent/Pane Name" in line for line in before), before
                        else:
                            assert before[0] == "  Themes · selected: dracula · preview: nord · keys", before
                            assert any(line.startswith("  > nord") for line in before), before
                            assert not any("Search:" in line for line in before), before
                        help_lines = popup.send(b"?")
                        assert help_lines[0] == expected_search_row(width, "f to search", "Help"), help_lines
                        assert help_lines[1] == "  Keys — Themes", help_lines
                        assert any("save theme" in line and "Enter" in line for line in help_lines), help_lines
                        assert not any("focus selected pane" in line or "next workspace" in line for line in help_lines), help_lines
                        popup.send(b"f")
                        searching = popup.send(b"?")
                        assert searching[0] == expected_search_row(width, "?", "Help"), searching
                        assert searching[1] == "  Keys — Themes", searching
                        assert any("show keys" in line for line in searching), searching
                        assert searching[-1] == "  Enter/Esc: return to keys · Backspace: erase", searching
                        navigation = popup.send(b"\x1b")
                        assert navigation[0] == expected_search_row(width, "?", "Help") and navigation[1] == "  Keys — Themes", navigation
                        assert "close keys" in navigation[-1], navigation
                        assert popup.send(b"q") == before, "nested help changed theme view, cursor or pane preview"
                        assert theme.read_text() == saved, "help saved or canceled a pending theme"
                    assert popup.send(b"\x1b") == select_before, "help changed remembered pane query, selection or viewport"
                    popup.finish(b"q")
                finally:
                    popup.abort()
            try:
                connection, _ = listener.accept()
            except BlockingIOError:
                pass
            else:
                connection.close()
                raise AssertionError("Themes help must never focus a pane")
    finally:
        theme.unlink()


def error_block_cases(binary, directory):
    config = {"select": {"next_row": ["J"] * 3, "next_tab": ["q"], "broken": None}}
    (directory / "status-colors.jsonc").write_text('{"working":false}')
    (directory / "theme.jsonc").write_text('{"theme":"bogus"}')
    popup = None
    try:
        popup = Popup(binary, directory, config, kitty=True, width=240, height=36)

        def check(raw, width, height):
            lines, wraps = screen(raw, width, height)
            assert wraps == 0, (width, height, lines)
            assert_source_rows(lines, directory, width, height)
            assert "Other diagnostics" not in raw and "ERROR: Configuration" not in raw and "ERROR: Keymap configuration" not in raw, raw
            assert "minimum content" not in raw, raw
            if height >= 3:
                assert lines[-2] == "─" * width, (width, height, lines)
                assert lines[-1].startswith("↑/k:"), lines
                if width >= 80:
                    assert lines[-1] == "↑/k: scroll up · ↓/j: scroll down · Enter/Esc/q: close", lines
                for row in raw.split("\r\n"):
                    if "ERROR:" in row:
                        assert "\x1b[1m\x1b[38;2;243;139;168mERROR:" in row, row
                        assert "\x1b[22m\x1b[38;2;205;214;244m" in row, row
            else:
                assert all(line.startswith("ERROR:") for line in lines), lines
                assert not any("─" in line for line in lines), lines
                assert not any("scroll up" in line for line in lines), lines
            return lines

        initial = check(popup.initial, 240, 36)
        for heading, filename in (("Maximum 2 keybinds per action - select mode", "keymaps.jsonc"), ("Unknown keymap actions - select mode", "keymaps.jsonc"), ("Keymap structure - select mode", "keymaps.jsonc"), ("Keymap collisions - select mode", "keymaps.jsonc"), ("Status colors invalid values", "status-colors.jsonc"), ("Theme invalid values", "theme.jsonc")):
            at = initial.index("ERROR: " + heading)
            assert initial[at + 1] == f"{filename}  {directory / filename}", initial
            source_raw = next(row for row in popup.initial.split("\r\n") if f"{filename}  " in row)
            assert f"{filename}  \x1b[38;2;108;112;134m\x1b[2m" in source_raw, source_raw
            assert "\x1b[22m\x1b[38;2;205;214;244m" in source_raw, source_raw
            end = next(row for row in range(at + 1, len(initial)) if initial[row].startswith("─"))
            assert sum(filename in line for line in initial[at + 1:end]) == 1, initial
        for heading in ("Maximum 2 keybinds per action - select mode", "Unknown keymap actions - select mode", "Keymap structure - select mode", "Keymap collisions - select mode", "Status colors invalid values", "Theme invalid values"):
            assert "ERROR: " + heading in initial, initial
        assert initial[-3] == "", "short content must leave padding above fixed footer"
        for width, height in ((67, 12), (79, 15), (80, 14), (80, 15), (40, 3), (40, 2), (40, 1), (162, 36), (80, 15)):
            fcntl.ioctl(popup.master, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))
            popup.width, popup.height = width, height
            check(read_frame(popup.output), width, height)
            for _ in range(100):
                os.write(popup.master, b"k")
                first = check(read_frame(popup.output), width, height)
            small = width < 80 or height < 15
            if height > 2:
                assert first[0].startswith("ERROR: Popup too small") == small, (width, height, first)
            collected = "".join(first[:-2] if height >= 3 else first)
            for _ in range(50):
                os.write(popup.master, b"j")
                lines = check(read_frame(popup.output), width, height)
                collected += "".join(lines[:-2] if height >= 3 else lines)
            assert "unknownthemebogus" in collected.replace(" ", ""), (width, height, collected)
            normalized = collected.replace(" ", "").replace("ERROR:", "")
            assert ("need80x15" in normalized) == small, (width, height, collected)
            if small:
                assert f"actual{width}x{height}" in normalized and "Enlargepopupandreopen." in normalized, collected
            for prefix in ("select.", "select:", "select |"):
                assert prefix not in collected, collected
        popup.finish(b"q")
    finally:
        if popup:
            popup.abort()
        (directory / "status-colors.jsonc").unlink()
        (directory / "theme.jsonc").unlink()


def long_source_block_cases(binary, directory):
    for kind, extension in (("fields", "jsonc"), ("syntax", "jsonc"), ("syntax", "json"), ("io", "json")):
        with tempfile.TemporaryDirectory(dir="/tmp/opencode", prefix="crossroads-source-") as temporary:
            config_dir = Path(temporary) / ("long-source-component-" * 7)
            config_dir.mkdir()
            (config_dir / "herdr").write_text((directory / "herdr").read_text())
            (config_dir / "herdr").chmod(0o700)
            for name, content in (("keymaps", '{"select":{"next_row":[]}}'), ("status-colors", '{"working":false}'), ("theme", '{"theme":"bogus"}')):
                target = config_dir / f"{name}.{extension}"
                if kind == "io":
                    target.mkdir()
                else:
                    target.write_text("{" if kind == "syntax" else content)
            config = None if extension == "json" else "{" if kind == "syntax" else {"select": {"next_row": []}}
            for width, height in ((240, 36), (67, 12), (40, 3), (40, 1), (80, 15)):
                popup = Popup(binary, config_dir, config, kitty=True, width=width, height=height)
                try:
                    lines, wraps = screen(popup.initial, width, height)
                    assert wraps == 0, lines
                    rows = []
                    for _ in range(1000):
                        rows.append(lines[0])
                        down = popup.send(b"j")
                        if height >= 3:
                            assert lines[-2] == down[-2] == "─" * width, lines
                            assert lines[-1] == down[-1], (lines, down)
                        else:
                            assert all(line.startswith("ERROR:") for line in down), down
                            assert not any("─" in line for line in down), down
                        # Tiny IO pages contain two size details followed by
                        # three identical one-row IO details, without spacers.
                        # Identical adjacent frames cannot signal scroll end.
                        tiny_io = height <= 2 and kind == "io"
                        at_end = len(rows) == 2 + 3 - (height - 1) if tiny_io else down == lines
                        if at_end:
                            assert down == lines, (lines, down)
                            rows.extend(lines[1:height - 2] if height >= 3 else lines[1:])
                            break
                        lines = down
                    else:
                        raise AssertionError("source and diagnostics did not reach scroll end")
                    text = "".join(rows).replace("ERROR: ", "")
                    if height >= 3:
                        for name in ("keymaps", "status-colors", "theme"):
                            filename = f"{name}.{extension}"
                            source = expected_source_row(config_dir, filename, width)
                            assert rows.count(source) == 1, (kind, width, height, rows)
                            source_at = rows.index(source)
                            assert rows[source_at - 1].startswith("ERROR:"), rows
                            assert not rows[source_at + 1].startswith("/tmp/"), rows
                            if width < 240:
                                assert source.endswith("…"), source
                        for at, line in enumerate(rows):
                            assert not line.startswith("/tmp/"), "no wrapped source continuations"
                    else:
                        assert str(config_dir) not in text and ".json" not in text, rows
                    normalized = text.replace(" ", "")
                    if kind == "fields":
                        for diagnostic in ("next_row:expectednonemptykeylist", "workingmustbe#RRGGBB", "unknownthemebogus"):
                            assert diagnostic in normalized, rows
                    elif kind == "syntax":
                        assert normalized.count("Unterminatedobject") == 3, rows
                    else:
                        assert normalized.count("directory") == 3, rows
                    popup.finish(b"q")
                finally:
                    popup.abort()


def input_protocol_cases(binary, directory):
    address = directory / "input-focus.sock"
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind(str(address))
        listener.listen()
        listener.setblocking(False)
        popup = None
        try:
            for kitty in [False, True]:
                popup = Popup(binary, directory, kitty=kitty, focus_socket=address)
                initial, _ = screen(popup.initial, 80, 15)
                assert initial[0] == expected_search_row(80, "f to search", "Select", browsing=True), initial
                # Recognized modifier sequences must never focus, navigate, close,
                # or leak their bytes into Select/Help search or theme controls.
                modified = (b"\n", b"\x08", b"\x1bf", b"\x1b[105;5u", b"\x1b[109;5u", b"\x1b[106;3u", b"\x1b[1;5A", b"\x1b[1;3B", b"\x1b[57351;5u")
                for open_key, close_key in ((None, None), (b"?", b"q"), (b"t", b"\x1b[27u"), (b"fx", b"\r"), (b"?fx", b"\rq")):
                    # Await each ordinary action's repaint before testing input.
                    lines = initial
                    for at in range(len(open_key or b"")):
                        lines = popup.send(open_key[at:at + 1], expected=lambda raw: True)
                    if open_key == b"t":
                        assert lines[0].startswith("  Themes · selected:"), lines
                    else:
                        mode = {None: "Select", b"?": "Help", b"fx": "Select", b"?fx": "Help"}[open_key]
                        query = "x" if open_key in (b"fx", b"?fx") else "f to search"
                        assert lines[0] == expected_search_row(80, query, mode, browsing=open_key is None), lines
                        assert ("Backspace: erase" in lines[-1]) == (query == "x"), lines
                    for sequence in modified:
                        actual = popup.send(sequence)
                        assert actual == lines, ("kitty", kitty, "open_key", open_key, "sequence", sequence, "expected", lines, "actual", actual, "termios", termios.tcgetattr(popup.slave))
                        assert popup.child.poll() is None
                    if close_key:
                        for action in ((b"\r", b"q") if close_key == b"\rq" else (close_key,)):
                            popup.send(action)
                    if open_key in (b"fx", b"?fx"):
                        popup.send(b"r")
                popup.finish(b"q")

                # The first Esc returns from search; the second starts the arrow.
                popup = Popup(binary, directory, kitty=kitty, focus_socket=address)
                for action in (b"j", b"f", b"S", b"a", b"m", b"e"):
                    lines = popup.send(action, expected=lambda raw: True)
                assert lines[0] == expected_search_row(80, "Same", "Select") and "Backspace: erase" in lines[-1], lines
                def arrow_complete(raw):
                    lines, _ = screen(raw, 80, 15)
                    return lines[0] == expected_search_row(80, "Same", "Select", browsing=True) and "Backspace: erase" not in lines[-1] and any(line.startswith("  >") and "Claude" in line for line in lines)
                start = time.monotonic()
                lines = popup.send(b"\x1b\x1b[A", expected=arrow_complete)
                elapsed = time.monotonic() - start
                assert elapsed < 0.095, ("a complete double-Esc arrow must not wait for timeout", elapsed)
                assert lines[0] == expected_search_row(80, "Same", "Select", browsing=True) and "Backspace: erase" not in lines[-1], lines
                assert any(line.startswith("  >") and "Claude" in line for line in lines), lines
                assert popup.child.poll() is None
                popup.send(b"f")
                # Both Esc keys must run without closing stdin or the PTY master.
                popup.finish(b"\x1b\x1b")

                # Rapid Esc+q is Alt+q, not return/close; q cannot become search text.
                popup = Popup(binary, directory, kitty=kitty, focus_socket=address)
                for action in (b"f", b"c", b"o", b"d", b"e", b"x"):
                    lines = popup.send(action, expected=lambda raw: True)
                assert lines[0] == expected_search_row(80, "codex", "Select") and "Backspace: erase" in lines[-1], lines
                os.write(popup.master, b"\x1bq")
                # Stop at a full frame boundary; do not consume a partial later
                # repaint into the output-gap reader before measuring Esc.
                raw = read_frame(popup.output, expected=lambda raw: True)
                lines, wraps = screen(raw, 80, 15)
                assert wraps == 0, lines
                assert lines[0] == expected_search_row(80, "codex", "Select") and "Backspace: erase" in lines[-1], lines
                assert popup.child.poll() is None, "Alt+q must not close search"
                # Now exercise actual standalone Esc, then q, with stdin still open.
                start = time.monotonic()
                os.write(popup.master, b"\x1b")
                read_search_escape(popup.output, start, "codex", lines)
                assert popup.child.poll() is None, "Esc must return to navigation, not close"
                popup.finish(b"q")

            # A reply after the opening probe must not enable Kitty or remove configuration errors.
            popup = Popup(binary, directory, {"select": {"close": ["Ctrl+i"]}}, focus_socket=address)
            assert "Unsupported keymap keys - select mode" in popup.initial and "Ctrl+i" in popup.initial, popup.initial
            os.write(popup.master, b"\x1b[?1u")
            assert not select.select([popup.master], [], [], 0.15)[0], "late Kitty response must be consumed without output or push"
            os.write(popup.master, b"\x1b[B")
            raw = read_frame(popup.output)
            assert "\x1b[>1u" not in raw and "\x1b[<u" not in raw, "late reply must not acquire protocol ownership"
            lines, wraps = screen(raw, 80, 15)
            assert wraps == 0 and any("Unsupported keymap keys - select mode" in line for line in lines) and any("Ctrl+i" in line for line in lines), lines
            popup.finish(b"q")

            def searching_codex(raw):
                lines, _ = screen(raw, 80, 15)
                return lines[0] == expected_search_row(80, "codex", "Select") and "Backspace: erase" in lines[-1]
            def navigation_codex(raw):
                lines, _ = screen(raw, 80, 15)
                return lines[0] == expected_search_row(80, "codex", "Select", browsing=True) and "Backspace: erase" not in lines[-1]
            def pane_three(raw):
                lines, _ = screen(raw, 80, 15)
                return any(line.startswith("  >") and "pane 3" in line for line in lines)
            for kitty in [False, True]:
                popup = Popup(binary, directory, kitty=kitty, focus_socket=address, probe_input=b"j\x1b[B", initial_frame=pane_three)
                initial, wraps = screen(popup.initial, 80, 15)
                assert wraps == 0 and any(line.startswith("  >") and "pane 3" in line for line in initial), initial
                assert "Backspace: erase" not in initial[-1], initial
                popup.finish(b"q")

                # Preserve input preceding the probe response, including a pending Esc.
                popup = Popup(binary, directory, kitty=kitty, focus_socket=address, probe_input=b"j\x1b[Bfcodex\x1b", initial_frame=searching_codex)
                initial, wraps = screen(popup.initial, 80, 15)
                assert wraps == 0 and initial[0] == expected_search_row(80, "codex", "Select") and "Backspace: erase" in initial[-1], initial
                raw = read_frame(popup.output, expected=navigation_codex)
                lines, wraps = screen(raw, 80, 15)
                assert wraps == 0 and lines[0] == expected_search_row(80, "codex", "Select", browsing=True) and "Backspace: erase" not in lines[-1], lines
                assert popup.child.poll() is None
                popup.finish(b"q")

            try:
                connection, _ = listener.accept()
            except BlockingIOError:
                pass
            else:
                connection.close()
                raise AssertionError("input/protocol cases must never request pane focus")
        finally:
            if popup:
                popup.abort()


if __name__ == "__main__":
    main(sys.argv[1])
