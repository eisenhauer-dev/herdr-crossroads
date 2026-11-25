"""Portable marker/current-screen checks; native ConPTY APIs are not invoked."""
import queue
import ast
from pathlib import Path
import runpy
import tempfile
import unittest
from unittest.mock import Mock, patch


with patch("ctypes.WinDLL", create=True, return_value=Mock()):
    Console = runpy.run_path(str(Path(__file__).with_name("windows_support.py")))["Console"]


class ConsoleMarkerTests(unittest.TestCase):
    def test_native_mouse_flow_observes_selection_and_opt_out_separately(self):
        tree = ast.parse(Path(__file__).with_name("test_windows_acceptance.py").read_text(encoding="utf-8"))
        method = next(node for node in ast.walk(tree) if isinstance(node, ast.FunctionDef)
                      and node.name == "test_mouse_search_help_origin_theme_save_wheel_optout_and_cleanup")
        tables = [node for node in ast.walk(method) if isinstance(node, ast.Call)
                  and isinstance(node.func, ast.Attribute) and node.func.attr == "until_table"]
        self.assertGreaterEqual(len(tables), 6, "mouse acceptance needs specific before/after table states, not transcript substrings")
        selections = [ast.literal_eval(keyword.value) for call in tables for keyword in call.keywords
                      if keyword.arg == "selected"]
        self.assertIn((0, "Claude"), selections)
        self.assertIn((0, "pane 3"), selections)
        self.assertIn((0, "codex"), selections)
        self.assertGreaterEqual(sum(keyword.arg == "capture" and isinstance(keyword.value, ast.Constant)
                                    and keyword.value.value is False
                                    for call in tables for keyword in call.keywords), 3)

    def console(self, *chunks):
        console = Console.__new__(Console)
        console.output = bytearray()
        console.queue = queue.Queue()
        for chunk in (*chunks, b""):
            console.queue.put(chunk)
        return console

    def test_search_highlight_is_one_label_despite_sgr_and_fragmented_reads(self):
        output = (b"\x1b[27X\x1b[38;2;180;190;254m\x1b[4m\x1b[27Ccod"
                  b"\x1b[38;2;205;214;244m\x1b[24mex\x1b[16X")
        self.assertNotIn(b"codex", output)
        for split in range(1, len(output)):
            with self.subTest(split=split):
                console = self.console(output[:split], output[split:])
                result = console.until(b"codex")
                self.assertIn(b"ex", result)
                self.assertEqual(result, bytes(console.output))
                self.assertTrue(output.startswith(result))

    def test_controls_do_not_join_labels_across_cells_lines_or_redraws(self):
        for control in (b"\x1b[1C", b"\x1b[1D", b"\x1b[2J", b"\x1b[H",
                        b"\r", b"\n", b"\t", b"\b", b"\x1b[", b"\x1b[31",
                        b"\x1b[?31m", b"\x1b[31 m", b"\x1b[31\nm"):
            with self.subTest(control=control):
                console = self.console(b"cod" + control, b"ex")
                with self.assertRaisesRegex(AssertionError, "output closed before b'codex'"):
                    console.until(b"codex")

    def test_reset_does_not_join_old_and_new_labels(self):
        console = self.console()
        console.output.extend(b"cod")
        console.reset_output()
        console.queue.put(b"ex")
        console.queue.put(b"")
        with self.assertRaisesRegex(AssertionError, "output closed before b'codex'"):
            console.until(b"codex")

    def test_control_string_payloads_are_not_visible_labels(self):
        for introducer in (b"\x1b]0;", b"\x1bP", b"\x1bX", b"\x1b^", b"\x1b_"):
            for ending in (b"\x07", b"\x1b\\", b""):
                with self.subTest(introducer=introducer, ending=ending):
                    console = self.console(introducer + b"codex", ending or b"\x1b")
                    with self.assertRaisesRegex(AssertionError, "output closed before b'codex'"):
                        console.until(b"codex")

    def test_bel_does_not_expose_non_osc_control_string_payloads(self):
        for introducer in (b"\x1bP", b"\x1bX", b"\x1b^", b"\x1b_"):
            for ending in (b"\x1b\\", b"", b"\x1b"):
                output = introducer + b"q\x07codex" + ending
                for split in range(1, len(output) + 1):
                    with self.subTest(introducer=introducer, ending=ending, split=split):
                        console = self.console(output[:split], output[split:])
                        with self.assertRaisesRegex(AssertionError, "output closed before b'codex'"):
                            console.until(b"codex")

    def test_labels_after_real_control_string_terminators_are_visible(self):
        for introducer, ending in ((b"\x1b]0;", b"\x07"), (b"\x1b]0;", b"\x1b\\"),
                                   (b"\x1bP", b"\x1b\\"), (b"\x1bX", b"\x1b\\"),
                                   (b"\x1b^", b"\x1b\\"), (b"\x1b_", b"\x1b\\")):
            payload = b"q" if introducer == b"\x1b]0;" else b"q\x07codex"
            output = introducer + payload + ending + b"ter\x1b[24mminal"
            for split in range(1, len(output) + 1):
                with self.subTest(introducer=introducer, ending=ending, split=split):
                    console = self.console(output[:split], output[split:])
                    self.assertEqual(console.until(b"terminal"), output)

    def test_plain_and_sgr_labels_work_with_byte_sized_reads(self):
        for output in (b"selected: terminal", b"selected: \x1b[m\x1b[38:2::1:2:3mterminal"):
            with self.subTest(output=output):
                console = self.console(*(bytes([byte]) for byte in output))
                self.assertEqual(console.until(b"selected: terminal"), output)

    def test_raw_protocol_mode_keeps_exact_bytes_and_does_not_ignore_sgr(self):
        output = b"cod\x1b[24mex"
        console = self.console(output)
        self.assertEqual(console.until(b"\x1b[24m", raw=True), output)
        with self.assertRaisesRegex(AssertionError, "output closed before b'codex'"):
            console.until(b"codex", raw=True)

    def test_timeout_preserves_raw_diagnostics_and_default_five_second_deadline(self):
        output = b"cod\x1b[24m"
        for times in ([0, 5], [0, 0]):
            with self.subTest(times=times):
                console = self.console()
                console.output.extend(output)
                console.queue = Mock()
                console.queue.get.side_effect = queue.Empty
                with patch.dict(Console.until.__globals__, time=Mock(monotonic=Mock(side_effect=times))):
                    with self.assertRaises(AssertionError) as caught:
                        console.until(b"codex")
                self.assertIn("missing b'codex'", str(caught.exception))
                self.assertIn(repr(output), str(caught.exception))
                if times[-1] == 0:
                    console.queue.get.assert_called_once_with(timeout=5)
                else:
                    console.queue.get.assert_not_called()

    def test_reader_error_is_not_hidden_by_label_matching(self):
        error = OSError("fixture read failed")
        console = self.console(b"cod\x1b[24m", error)
        with self.assertRaises(OSError) as caught:
            console.until(b"codex")
        self.assertIs(caught.exception, error)


class ConsoleTableTests(unittest.TestCase):
    panes = ("Claude", "Same", "pane 3", "pane 4", "pane 1", "codex", "pane 2")

    def test_rendered_compact_empty_select_message_and_hint_are_not_panes(self):
        from terminal_screen import Screen
        lines = (Path(__file__).parent / "fixtures/empty-select-compact.txt").read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(lines), 15)
        raw = ("\x1b[H\x1b[2J" + "\r\n".join(lines) + "\x1b[?25l").encode()
        console = self.console(*(bytes([byte]) for byte in raw))
        console.screen = Screen(rows=15, cols=80)
        console.until_table(mode="Select", query="Explicit task", selected=None, panes=())

    def test_rendered_empty_select_has_no_panes_and_rejects_stale_or_incomplete_body(self):
        # Current 120x30 renderer output with a metadata-only query and remapped keys.
        lines = (Path(__file__).parent / "fixtures/empty-select.txt").read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(lines), 30)

        def paint(rows):
            return ("\x1b[H\x1b[2J" + "\r\n".join(rows) + "\x1b[?25l").encode()

        expected = dict(mode="Select", query="Explicit task", selected=None, panes=())
        actual = self.console(paint(lines)).until_table(**expected)
        self.assertEqual(actual["panes"], ())
        for row, replacement in ((5, "  > Same       Same       Claude"),
                                 (5, "  > Same".ljust(lines[2].index("Agent/Pane Name")) + "Claude"),
                                 (14, ""), (15, ""), (15, "  R: reset search · A: agents")):
            stale = lines.copy()
            stale[row] = replacement
            with self.subTest(row=row, replacement=replacement):
                with self.assertRaisesRegex(AssertionError, "closed before current table"):
                    self.console(paint(stale)).until_table(**expected)
                self.console(paint(stale), *(bytes([byte]) for byte in paint(lines))).until_table(**expected)

    def test_agent_cards_wait_for_current_filter_query_selection_and_complete_location(self):
        def paint(status="idle", query="codex", selected="codex", names=("codex",), location=True, details=()):
            rows = [f"  Search: {query}    MODE: AGENTS [{status}]", "  ────────"]
            for name in names:
                rows += [f"  {'> ' if name == selected else '  '}{name} | idle",
                         "    Same › Same › Pane" if location else "", ""]
            rows += [*("    " + line for line in details), "  ────────", "  Enter/Esc: agents  Backspace: erase"]
            return ("\x1b[2J\x1b[H" + "\r\n".join(rows)
                    + "\x1b[1;16H\x1b[?25h").encode()

        expected = dict(mode="Search", query="codex", selected=(0, "codex"), panes=("codex",), status="idle", details=())
        final = paint()
        for stale in (paint(status="all"), paint(query="wrong"), paint(selected="Claude"),
                      paint(names=("codex", "Claude")), paint(location=False), paint(details=("Titel: Stale task",))):
            with self.subTest(stale=stale):
                console = self.console(stale)
                with self.assertRaisesRegex(AssertionError, "closed before current table"):
                    console.until_table(**expected)
                console = self.console(stale, *(bytes([byte]) for byte in final))
                actual = console.until_table(**expected)
                self.assertEqual(actual["status"], "idle")
        details = ("Repository: Crossroads", "Branch: develop", "Titel: Explicit task")
        console = self.console(paint(details=details))
        self.assertEqual(console.until_table(**{**expected, "details": details})["details"], details)

    def test_empty_agent_cards_have_no_selection_or_stale_panes(self):
        raw = ("\x1b[2J\x1b[H  Search: f to search    MODE: AGENTS [blocked]\r\n"
               "  ────────\r\n\r\n  ────────\r\n    No matching agent panes\r\n  ────────\r\n"
               "  s: panes\x1b[?25l").encode()
        actual = self.console(raw).until_table(mode="Agent", query="f to search",
                                               selected=None, panes=(), status="blocked")
        self.assertEqual(actual["panes"], ())
        for stale in (raw.replace(b"No matching agent panes", b"                     "),
                      raw.replace("  ────────\r\n\r\n".encode(), b""),
                      raw.replace(b"\r\n\r\n", b"\r\n  > codex | idle\r\n")):
            with self.assertRaisesRegex(AssertionError, "closed before current table"):
                self.console(stale).until_table(mode="Agent", query="f to search",
                                                selected=None, panes=(), status="blocked")

    def test_native_mouse_sequence_retains_selection_through_reset_and_reopen(self):
        acceptance = runpy.run_path(str(Path(__file__).with_name("test_windows_acceptance.py")))
        case = acceptance["WindowsAcceptanceTests"]()
        # Model stable IDs separately from the visible fallback. Filtering alone
        # must not overwrite the ID last chosen by navigation. The Rust mouse
        # regression exercises these same transitions through the real Ui.
        ids = ("p-b", "p-a", "p-untitled", "p-untitled-2", "p-second-tab",
               "p-other", "p-other-untitled")
        fields = ("Claude Same", "Same", "pane 3", "pane 4", "pane 1",
                  "codex An extremely long pane name with a suffix", "pane 2")
        tables = []
        consoles = []
        with tempfile.TemporaryDirectory(prefix="crossroads-sequence-") as temporary:
            directory = Path(temporary)
            case.env = {"HERDR_PLUGIN_CONFIG_DIR": temporary}
            # Theme persistence and raw native controls remain native-suite
            # responsibilities; this replay checks every current-table assertion.

            def open_console():
                console = self.console()
                console.queue = queue.Queue()
                receive = console.queue.get
                console.queue.get = Mock(side_effect=lambda **_: receive(block=False)
                                         if not console.queue.empty() else b"")
                console.until = Mock()
                console.track_screen = Mock()
                console.exited = Mock(return_value=0)
                capture = not (directory / "keymaps.jsonc").exists()
                mode, query, selected_id, reset = "Select", "", ids[0], False
                theme_hovers = 0
                until_table = console.until_table

                def check_table(**expected):
                    actual = until_table(**expected)
                    tables.append(actual)
                    return actual

                def send(data):
                    nonlocal mode, query, reset, theme_hovers
                    if data.startswith(b"\x1b[<"):
                        for report in data.split(b"M")[:-1]:
                            button, x, y = map(int, report[3:].split(b";"))
                            if capture:
                                if button in (64, 65):
                                    pass  # All fixture rows fit; wheel preserves the stable ID.
                                elif (x, y) == (5, 1):
                                    mode = "Search"
                                elif (x, y) == (5, 15):
                                    reset = True
                                elif button == 35 and (x, y) == (5, 5):
                                    theme_hovers += 1
                                elif button == 0 and (x, y) == (5, 5) and theme_hovers == 2:
                                    (directory / "theme.jsonc").write_text('{"theme":"terminal"}')
                    else:
                        for byte in data:
                            if byte == 13:
                                if reset:
                                    query, reset = "", False
                                mode = "Select"
                            elif mode == "Search":
                                query = query[:-1] if byte == 127 else query + chr(byte)
                            elif byte == ord("f"):
                                mode = "Search"
                    visible = [i for i, field in enumerate(fields) if query.lower() in field.lower()]
                    names = tuple("codex (An extremel…" if query == "pane" and i == 5 else self.panes[i]
                                  for i in visible)
                    selected = next((at for at, i in enumerate(visible) if ids[i] == selected_id), 0)
                    console.queue.put(self.paint(mode=mode, query=query or ("" if mode == "Search" else "f to search"),
                                                 panes=names, selected=selected, capture=capture))

                console.send = send
                console.until_table = check_table
                consoles.append(console)
                send(b"")
                return console

            case.console = open_console
            case.test_mouse_search_help_origin_theme_save_wheel_optout_and_cleanup()
        self.assertEqual(len(consoles), 3)
        self.assertEqual(len(tables), 23)
        self.assertEqual(tables[11]["selected"], (0, "Claude"))
        self.assertEqual(tables[12]["selected"], (0, "Claude"))

    def paint(self, *, mode="Select", query="f to search", panes=None, selected=0, capture=False):
        panes = self.panes if panes is None else panes
        left = f"  Search: {query}"
        badge = "MODE: PANES"
        lines = [left + " " * (118 - len(left) - len(badge)) + badge,
                 "  " + "─" * 116,
                 f"    {'Workspace':12} {'Tab':8} {'Agent/Pane Name':24} Status",
                 "  " + "─" * 116]
        lines.extend(f"  {'>' if index == selected else ' '} {'Same':12} {'Same':8} {name:24} working"
                     for index, name in enumerate(panes))
        lines.append("  " + "─" * 116)
        lines.append("  Enter/Esc: panes  Backspace: erase" if mode == "Search" else "  Esc: exit")
        cursor = f"\x1b[1;{11 + len(query)}H\x1b[?25h" if mode == "Search" else "\x1b[?25l"
        return (f"\x1b[?1003;1006{'h' if capture else 'l'}\x1b[H\x1b[2J" + "\r\n".join(lines) + cursor).encode()

    def console(self, *chunks):
        console = Console.__new__(Console)
        console.output = bytearray()
        console.queue = queue.Queue()
        console.track_screen()
        for chunk in (*chunks, b""):
            console.queue.put(chunk)
        return console

    def selected(self, console, selected):
        return console.until_table(mode="Select", query="f to search", selected=selected, panes=self.panes)

    def test_selection_changing_wheel_fails_preserved_selection_contract(self):
        console = self.console(self.paint(selected=1))
        console.until(b"> ")  # A marker alone accepts a selection-changing wheel.
        with self.assertRaisesRegex(AssertionError, "closed before current table"):
            self.selected(console, (0, "Claude"))

    def test_selected_pane_follows_cursor_only_native_diffs_across_output_resets(self):
        console = self.console(self.paint(selected=0), b"\x1b[5;3H  \x1b[6;3H> ")
        self.selected(console, (0, "Claude"))
        console.reset_output()
        self.assertEqual(self.selected(console, (1, "Same"))["selected"], (1, "Same"))

    def test_broken_opt_out_wheel_is_detected_before_filter_hides_navigation(self):
        barrier = self.paint(mode="Search", query="", selected=1)
        filtered = self.paint(mode="Search", query="codex", panes=("codex",), selected=0)
        self.console(barrier, filtered).until(b"codex")  # The old compound check passes.
        console = self.console(barrier, filtered)
        with self.assertRaisesRegex(AssertionError, "closed before current table"):
            console.until_table(mode="Search", query="", selected=(0, "Claude"), panes=self.panes, capture=False)

    def test_opt_out_rejects_active_capture_even_with_correct_query_and_result(self):
        raw = self.paint(mode="Search", query="codex", panes=("codex",), capture=True)
        console = self.console(raw)
        console.until(b"codex")
        with self.assertRaisesRegex(AssertionError, "closed before current table"):
            console.until_table(mode="Search", query="codex", selected=(0, "codex"), panes=("codex",), capture=False)

    def test_exact_keyboard_query_and_filtered_rows_reject_substring_and_stale_panes(self):
        for query, panes, selected in [("fcodex", (), None), ("codexq", (), None),
                                       ("codex ", ("codex",), 0),
                                       ("codex", ("codex", "Claude"), 0)]:
            with self.subTest(query=query, panes=panes):
                raw = self.paint(mode="Search", query=query, panes=panes, selected=selected)
                console = self.console(raw)
                console.until(b"codex")
                with self.assertRaisesRegex(AssertionError, "closed before current table"):
                    console.until_table(mode="Search", query="codex", selected=(0, "codex"), panes=("codex",), capture=False)

    def test_exact_keyboard_query_and_single_filtered_result_accept_fragmented_native_output(self):
        raw = self.paint(mode="Search", query="codex", panes=("codex",))
        raw = raw.replace(b"codex", b"cod\x1b[31mex\x1b[m")
        console = self.console(*(bytes([byte]) for byte in raw))
        actual = console.until_table(mode="Search", query="codex", selected=(0, "codex"), panes=("codex",), capture=False)
        self.assertEqual(actual["query"], "codex")
        self.assertEqual(actual["panes"], ("codex",))

    def test_opt_out_checks_current_delivery_state_not_historical_outer_enable_bytes(self):
        raw = b"\x1b[?1003;1006h" + self.paint(capture=False)
        console = self.console(raw)
        actual = console.until_table(mode="Select", query="f to search", selected=(0, "Claude"), panes=self.panes, capture=False)
        self.assertFalse(actual["capture"])
        self.assertIn(b"\x1b[?1003;1006h", console.output)

    def test_table_wait_keeps_transport_errors_and_five_second_deadline(self):
        console = self.console(OSError("fixture read failed"))
        with self.assertRaisesRegex(OSError, "fixture read failed"):
            self.selected(console, (0, "Claude"))
        console = self.console()
        console.queue = Mock()
        console.queue.get.side_effect = queue.Empty
        with patch.dict(Console.until_table.__globals__, time=Mock(monotonic=Mock(side_effect=[0, 0]))):
            with self.assertRaisesRegex(AssertionError, "missing current table"):
                self.selected(console, (0, "Claude"))
        console.queue.get.assert_called_once_with(timeout=5)


if __name__ == "__main__":
    unittest.main()
