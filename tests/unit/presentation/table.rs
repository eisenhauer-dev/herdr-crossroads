use super::{ui, Ui};
use crate::input::Key;
use crate::selection::Mode;
use crate::test_support::*;
use crate::topology::{annotate_worktrees, rows};
use ratatui::buffer::CellWidth;
use serde_json::Value;

#[test]
fn filtered_source_heading_uses_number_when_label_is_clipped_away() {
    let mut state = ui();
    state
        .rows
        .retain(|row| matches!(row.id.as_str(), "p-b" | "p-other"));
    state.rows[0].workspace_number = 100;
    state.rows[1].linked_worktree = true;
    state.rows[1].worktree_source = Some(state.rows[0].workspace_id.clone());
    state.query = "codex".into();
    assert_eq!(state.visible(), [1]);

    for (width, label, expected) in [
        (12, "Project", "100"),
        (16, "Project", "S… [#100]"),
        (17, " Project", "So… [#100]"),
        (17, "界Project", "So… [#100]"),
        (17, "Project", "Source: P…"),
        (18, "…Project", "Source: ……"),
        (80, "Project", "Source: Project"),
    ] {
        state.rows[0].workspace = label.into();
        let frame = state.frame_width(width);
        assert_eq!(
            frame.lines().nth(4),
            Some(format!("    {expected}").as_str()),
            "width={width}: {frame}"
        );
    }
    assert_eq!(state.query, "codex");
    assert_eq!(state.selected.as_deref(), Some("p-b"));
}

#[test]
fn filtered_source_headings_disambiguate_only_colliding_hidden_parents() {
    let label = "Shared parent label ".repeat(6);
    let workspaces = [
        ("north", u64::MAX - 2, label.trim()),
        ("south", u64::MAX - 1, label.trim()),
        ("west", u64::MAX, "Other project"),
        ("unused", 0, "Other project"),
        ("north-child", 1, "Result north"),
        ("south-child", 2, "Result south"),
        ("west-child", 3, "Result west"),
    ];
    let snapshot = serde_json::json!({"result":{"type":"session_snapshot","snapshot":{
        "workspaces": workspaces.map(|(id, number, label)| serde_json::json!({"workspace_id":id,"number":number,"label":label})),
        "tabs": workspaces.map(|(id, _, _)| serde_json::json!({"workspace_id":id,"tab_id":"tab","number":1,"label":"Shell"})),
        "panes": workspaces.map(|(id, _, _)| serde_json::json!({"workspace_id":id,"tab_id":"tab","pane_id":id,"label":id})),
        "agents": [],
    }}});
    let mut items = rows(&snapshot.to_string(), None, 80).unwrap();
    for row in &mut items {
        if let Some(parent) = row.workspace_id.strip_suffix("-child") {
            row.linked_worktree = true;
            row.worktree_source = Some(parent.to_owned());
        }
    }
    let mut state = Ui::new(items);
    state.popup_size = Some((80, 15));
    state.selected = Some("south-child".into());
    assert!(!state.frame_width(80).contains("Source:"));
    state.query = "Result".into();
    let frame = state.layout(80, 15, true);
    let headings: Vec<_> = frame
        .iter()
        .enumerate()
        .map(|(y, line)| (y, super::without_sgr(line)))
        .filter(|(_, line)| line.trim_start().starts_with("Source:"))
        .collect();
    assert_eq!(headings.len(), 3, "{frame:?}");
    for ((y, heading), (number, pane)) in headings.iter().zip([
        (u64::MAX - 2, "north-child"),
        (u64::MAX - 1, "south-child"),
        (0, "west-child"),
    ]) {
        if number == 0 {
            assert_eq!(heading.trim(), "Source: Other project");
        } else {
            assert!(heading.contains("…"), "{heading}");
            assert!(heading.ends_with(&format!(" [#{number}]")), "{heading}");
        }
        assert!(heading.cell_width() <= 78, "{heading}");
        assert!(frame[y + 1].contains(pane), "{frame:?}");
        assert!(!state
            .mouse
            .borrow()
            .hits
            .iter()
            .any(|(_, row, _, _)| row == y));
    }
    assert_eq!(state.query, "Result");
    assert_eq!(state.selected.as_deref(), Some("south-child"));

    let south = state
        .rows
        .iter_mut()
        .find(|row| row.workspace_id == "south")
        .unwrap();
    south.workspace.push_str(" South");
    let narrow = state.frame_width(80);
    assert!(narrow.contains(&format!("[#{}]", u64::MAX - 2)), "{narrow}");
    assert!(narrow.contains(&format!("[#{}]", u64::MAX - 1)), "{narrow}");
    let wide = state.frame_width(160);
    assert_eq!(wide.matches("Source: Shared parent label").count(), 2);
    assert!(!wide.contains("[#"), "{wide}");
    assert!(wide.contains("label South"), "{wide}");

    let headings_for = |state: &mut Ui, labels: [&str; 3]| {
        for (i, (id, label)) in ["north", "south", "west"]
            .into_iter()
            .zip(labels)
            .enumerate()
        {
            let row = state
                .rows
                .iter_mut()
                .find(|row| row.workspace_id == id)
                .unwrap();
            row.workspace = label.into();
            row.workspace_number = i as u64 + 1;
        }
        state
            .frame_width(80)
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("Source:"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        [
            headings_for(&mut state, ["Project", "Project ", "Other project"]),
            headings_for(&mut state, ["Project", "Project", "Project [#1]"]),
            headings_for(&mut state, ["Project", "Project\u{200b}", "Other project"]),
            headings_for(&mut state, ["Dev 👩\u{200d}💻", "Project", "Other project"]),
            headings_for(&mut state, ["Café", "Cafe\u{0301}", "Other project"]),
            headings_for(
                &mut state,
                ["Project Root", "Project\u{00a0}Root", "Other project"]
            ),
        ],
        [
            vec![
                "Source: Project [#1]",
                "Source: Project [#2]",
                "Source: Other project"
            ],
            vec![
                "Source: Project [#1]",
                "Source: Project [#2]",
                "Source: Project [#1] [#3]"
            ],
            vec![
                "Source: Project [#1]",
                "Source: Project [#2]",
                "Source: Other project"
            ],
            vec![
                "Source: Dev 👩\u{200d}💻",
                "Source: Project",
                "Source: Other project"
            ],
            vec![
                "Source: Café [#1]",
                "Source: Cafe\u{0301} [#2]",
                "Source: Other project"
            ],
            vec![
                "Source: Project Root [#1]",
                "Source: Project\u{00a0}Root [#2]",
                "Source: Other project"
            ],
        ]
    );
    for space in ['\u{202f}', '\u{2007}'] {
        let label = format!("Project{space}Root");
        assert_eq!(
            headings_for(&mut state, ["Project Root", &label, "Other project"]),
            [
                "Source: Project Root [#1]".to_owned(),
                format!("Source: {label} [#2]"),
                "Source: Other project".to_owned(),
            ]
        );
    }
    assert_eq!(
        [
            headings_for(&mut state, ["\u{200b}", "Project", "Other project"]),
            headings_for(&mut state, ["\u{200b}", "\u{2060}", "[#1]"]),
        ],
        [
            ["Source: [#1]", "Source: Project", "Source: Other project"],
            ["Source: [#1]", "Source: [#2]", "Source: [#1] [#3]"],
        ]
    );
    assert_eq!(
        [
            headings_for(&mut state, ["Project", "Project\u{034f}", "Other project"]),
            headings_for(&mut state, ["\u{034f}", "Project", "Other project"]),
        ],
        [
            [
                "Source: Project [#1]",
                "Source: Project [#2]",
                "Source: Other project",
            ],
            ["Source: [#1]", "Source: Project", "Source: Other project"],
        ]
    );
    assert_eq!(
        [
            headings_for(&mut state, ["Project", "Project\u{fe0f}", "Other project"]),
            headings_for(&mut state, ["\u{fe0f}", "Project", "Other project"]),
            headings_for(
                &mut state,
                ["Project", "Project\u{fe0e}\u{fe0f}", "\u{180f}\u{e0100}"],
            ),
            headings_for(
                &mut state,
                [
                    "Project Root",
                    "Project \u{fe00}Root \u{e0100}",
                    " \u{fe00}"
                ],
            ),
            headings_for(
                &mut state,
                ["Heart ❤", "Heart ❤\u{fe0f}", "Heart ❤\u{fe0f}\u{200d}🔥"],
            ),
            headings_for(
                &mut state,
                ["Wave 〰", "Wave 〰\u{fe0f}", "Key 1\u{fe0f}\u{20e3}"],
            ),
        ],
        [
            [
                "Source: Project [#1]",
                "Source: Project [#2]",
                "Source: Other project",
            ],
            ["Source: [#1]", "Source: Project", "Source: Other project"],
            [
                "Source: Project [#1]",
                "Source: Project [#2]",
                "Source: [#3]",
            ],
            [
                "Source: Project Root [#1]",
                "Source: Project Root [#2]",
                "Source: [#3]",
            ],
            [
                "Source: Heart ❤",
                "Source: Heart ❤\u{fe0f}",
                "Source: Heart ❤\u{fe0f}\u{200d}🔥"
            ],
            [
                "Source: Wave 〰",
                "Source: Wave 〰\u{fe0f}",
                "Source: Key 1\u{fe0f}\u{20e3}",
            ],
        ]
    );

    for control in ['\u{200d}', '\u{200c}'] {
        let label = format!("Project{control}");
        assert_eq!(
            headings_for(
                &mut state,
                ["Project", &label, "Dev A\u{200c}B 👩\u{200d}💻"]
            ),
            [
                "Source: Project [#1]",
                "Source: Project [#2]",
                "Source: Dev A\u{200c}B 👩\u{200d}💻"
            ],
            "U+{:04X}",
            control as u32
        );
        state.query = label;
        let matching_workspaces: Vec<_> = state
            .visible()
            .into_iter()
            .map(|i| state.rows[i].workspace_id.as_str())
            .collect();
        assert_eq!(matching_workspaces, ["south"]);
        state.query = "Result".into();
    }

    // The narrowest plaintext table has six cells for a source heading.
    headings_for(&mut state, ["Project", "Project", "Other project"]);
    state.popup_size = None;
    for row in state.rows.iter_mut().filter(|row| !row.linked_worktree) {
        row.workspace_number += 99;
    }
    let frame = state.frame_width(12);
    let headings: Vec<_> = frame.lines().skip(4).step_by(2).take(3).collect();
    assert_eq!(headings, ["    100", "    101", "    102"], "{frame}");

    for (north, south, expected) in [
        (1_000_000, 1_000_001, ["    ~0", "    ~1", "    102"]),
        (
            1_000_000_000,
            1_000_100_000,
            ["    ~0", "    ~1", "    102"],
        ),
        (
            1_000_099_999,
            1_000_199_999,
            ["    ~99999", "    ~0", "    102"],
        ),
    ] {
        for (id, number) in [("north", north), ("south", south)] {
            state
                .rows
                .iter_mut()
                .find(|row| row.workspace_id == id)
                .unwrap()
                .workspace_number = number;
        }
        let frame = state.frame_width(12);
        let headings: Vec<_> = frame.lines().skip(4).step_by(2).take(3).collect();
        assert_eq!(headings, expected, "{frame}");
        assert_eq!(state.frame_width(12), frame);
        assert_eq!(state.query, "Result");
        assert_eq!(state.selected.as_deref(), Some("south-child"));
    }

    // A matching parent is not a hidden source, even when its label collides.
    headings_for(&mut state, ["Project", "Project", "Other project"]);
    state
        .rows
        .iter_mut()
        .find(|row| row.workspace_id == "north")
        .unwrap()
        .pane = "Result north parent".into();
    let frame = state.frame_width(80);
    assert_eq!(frame.matches("Source: Project").count(), 1);
    assert!(!frame.contains("[#"), "{frame}");
    assert_eq!(state.selected.as_deref(), Some("south-child"));
}

#[test]
fn long_empty_preview_search_hint_wraps_and_centers_the_complete_block() {
    let mut state = ui();
    let (keymap, errors) = crate::keymap::Keymap::parse(
        r#"{"agent":{"reset_search":["Backspace","B"],"open_select":["Space","S"]},"themes":{"cancel":["Backspace"]}}"#,
    );
    assert!(errors.is_empty(), "{errors:?}");
    state.keymap = keymap;
    state.popup_size = Some((80, 15));
    state.key(Key::Char('a'));
    state.query = "zzzz-not-found".into();
    state.key(Key::Char('t'));
    state.key(Key::Char(' '));
    state.mode = Mode::Search;
    state.search_return = Mode::Themes;
    let hint = "Enter/Esc, then Backspace: cancel, then Backspace/B: reset search · Space/S: panes";
    for width in [80, 150, 80] {
        let frame = state.terminal_frame(width, 15);
        let lines: Vec<_> = frame.split("\r\n").map(super::without_sgr).collect();
        let block: Vec<_> = lines[4..13]
            .iter()
            .filter(|line| !line.trim().is_empty())
            .collect();
        assert_eq!(
            block[1..]
                .iter()
                .map(|line| line.trim())
                .collect::<Vec<_>>()
                .join(" "),
            hint,
            "{frame}"
        );
        assert_eq!(block.len(), if width == 80 { 3 } else { 2 }, "{frame}");
        let top = 4 + (9 - block.len()) / 2;
        assert!(lines[top].contains("No matching agent panes"), "{frame}");
        for line in block {
            assert_eq!(
                line.len() - line.trim_start().len(),
                2 + (width - 4 - line.trim().cell_width() as usize).div_ceil(2),
                "{frame}"
            );
        }
        assert_eq!(lines[13], format!("  {}", "─".repeat(width - 4)), "{frame}");
        assert_eq!(
            lines[14], "  Enter/Esc: preview  Backspace: erase",
            "{frame}"
        );
        assert!(
            state
                .mouse
                .borrow()
                .hits
                .iter()
                .all(|(_, _, _, hit)| !matches!(hit, crate::selection::Hit::Pane(_))),
            "{frame}"
        );
    }
    let plain = state.frame_width(80);
    let block: Vec<_> = plain
        .lines()
        .skip_while(|line| !line.contains("No matching agent panes"))
        .take_while(|line| !line.contains('─'))
        .collect();
    assert_eq!(block.len(), 3, "{plain}");
    assert_eq!(
        block[1..]
            .iter()
            .map(|line| line.trim())
            .collect::<Vec<_>>()
            .join(" "),
        hint,
        "{plain}"
    );
    for line in block {
        assert_eq!(
            line.len() - line.trim_start().len(),
            2 + (76 - line.trim().cell_width() as usize).div_ceil(2),
            "{plain}"
        );
    }
    assert!(!plain.contains('\x1b'), "{plain}");
}

#[test]
fn empty_agent_preview_hints_return_to_table_before_dispatching_bindings() {
    let mut state = ui();
    state.keymap = crate::keymap::Keymap::parse(r#"{"themes":{"cancel":["X"]}}"#).0;
    state.key(Key::Char('a'));
    state.query = "zzzz-not-found".into();
    state.key(Key::Char('t'));
    state.key(Key::Char(' '));
    let preview = state.frame_width(150);
    assert!(
        preview.contains("X: cancel, then r: reset search"),
        "{preview}"
    );
    state.mode = Mode::Search;
    state.search_return = Mode::Themes;
    let search = state.frame_width(150);
    assert!(
        search.contains("Enter/Esc, then X: cancel, then r: reset search"),
        "{search}"
    );
}

#[test]
fn empty_agent_message_uses_snapshot_membership_not_live_agent_names() {
    let mut state = ui();
    state.key(Key::Char('a'));
    let mut items = rows(SNAPSHOT, Some("p-self"), 160).unwrap();
    for row in &mut items {
        row.agent.clear();
    }
    state.replace_rows(items);
    state.query = "zzzz-not-found".into();
    let frame = state.frame_width(150);
    assert!(frame.contains("No matching agent panes"), "{frame}");
    state.replace_rows(Vec::new());
    let frame = state.frame_width(150);
    assert!(frame.contains("No agent panes"), "{frame}");
}

#[test]
fn table_headers_are_italic_without_leaking_into_body_or_footer() {
    for theme in ["catppuccin", "catppuccin-latte", "terminal"] {
        let mut state = ui();
        state.auto_name = theme;
        state.popup_size = Some((80, 15));
        for agent in [false, true] {
            if agent {
                state.key(Key::Char('a'));
            }
            for (width, height) in [(80, 15), (150, 30), (110, 15), (80, 15)] {
                let frame = state.0.terminal_frame(width, height);
                let lines: Vec<_> = frame.split("\r\n").collect();
                assert_eq!(lines[2].contains("\x1b[3mWorkspace"), !agent, "{frame}");
                assert_eq!(lines[2].contains("\x1b[23m"), !agent, "{frame}");
                assert!(
                    lines
                        .iter()
                        .enumerate()
                        .all(|(y, line)| y == 2 || !line.contains("\x1b[3m")),
                    "{frame}"
                );
                assert!(!state.frame_width(width).contains('\x1b'));
            }
        }
    }
}

#[test]
fn empty_tables_center_messages_and_effective_hints_without_pane_hits() {
    use crate::keymap::{Context, Keymap};
    use crate::selection::{Hit, TableView};
    for theme in ["catppuccin", "catppuccin-latte", "terminal"] {
        for (agent, absent, message) in [
            (false, false, "No matching panes"),
            (true, false, "No matching agent panes"),
            (true, true, "No agent panes"),
        ] {
            let mut items = rows(SNAPSHOT, Some("p-self"), 160).unwrap();
            if absent {
                for row in &mut items {
                    row.agent.clear();
                }
            }
            let mut state = Ui::new(items);
            state.auto_name = theme;
            state.popup_size = Some((80, 15));
            state.keymap = Keymap::parse(r#"{"select":{"reset_search":["R"],"open_agent":["A"]},"agent":{"reset_search":["R"],"open_select":["S"]}}"#).0;
            if agent {
                state.key(Key::Char('A'));
            }
            state.query = "zzzz-not-found".into();
            for mode in [Mode::Select, Mode::Search] {
                state.mode = mode;
                for (width, height) in [(80, 15), (150, 30), (110, 15), (80, 15)] {
                    let frame = state.terminal_frame(width, height);
                    let lines: Vec<_> = frame
                        .split("\r\n")
                        .map(|line| super::without_sgr(&line.replace("\x1b[K", "")))
                        .collect();
                    let footer = if mode == Mode::Search {
                        1
                    } else {
                        state.hint_rows(
                            if agent {
                                Context::Agent
                            } else {
                                Context::Select
                            },
                            width,
                            height,
                        )
                    };
                    let bottom = height - footer - 1;
                    let y = 4 + (bottom - 4 - 2) / 2;
                    assert_eq!(lines.len(), height, "{frame}");
                    assert_eq!(
                        lines[y],
                        format!(
                            "{}{message}",
                            " ".repeat(2 + (width - 4 - message.len()).div_ceil(2))
                        ),
                        "{frame}"
                    );
                    let hint = lines[y + 1].trim();
                    assert_eq!(
                        lines[y + 1].find(hint),
                        Some(2 + (width - 4 - hint.cell_width() as usize).div_ceil(2)),
                        "{frame}"
                    );
                    assert!(
                        hint.contains(if agent { "S: panes" } else { "A: agents" }),
                        "{frame}"
                    );
                    assert_eq!(hint.contains("R: reset search"), !absent, "{frame}");
                    assert_eq!(
                        hint.starts_with("Enter/Esc, then "),
                        mode == Mode::Search,
                        "{frame}"
                    );
                    assert!(lines[0].starts_with("  Search:"), "{frame}");
                    assert!(lines[bottom].contains('─'), "{frame}");
                    assert!(
                        !state
                            .mouse
                            .borrow()
                            .hits
                            .iter()
                            .any(|(_, _, _, hit)| matches!(hit, Hit::Pane(_))),
                        "{frame}"
                    );
                    assert_eq!(
                        state.table_view,
                        if agent {
                            TableView::Agent
                        } else {
                            TableView::Select
                        }
                    );
                }
            }
        }
    }
}

#[test]
fn header_rule_is_solid_full_width_in_compact_wide_search_and_theme_preview() {
    for width in [80, 109, 110, 150] {
        for mode in [Mode::Select, Mode::Search, Mode::Themes] {
            let mut state = ui();
            state.popup_size = Some((80, 15));
            state.mode = mode;
            state.theme_table_preview = state.mode == Mode::Themes;
            let header_at = 2 + usize::from(state.mode == Mode::Themes);
            for query in ["", "codex", "no matching pane"] {
                state.query = query.into();
                let frame = state.terminal_frame(width, 15);
                let lines: Vec<_> = frame.split("\r\n").collect();
                assert_eq!(lines.len(), 15, "{frame}");
                assert!(lines[header_at].contains("Agent/Pane Name"), "{frame}");
                assert_eq!(
                    lines[header_at + 1],
                    format!("  \x1b[2m{}\x1b[22m", "─".repeat(width - 4)),
                    "width={width}, mode={:?}: {frame}",
                    state.mode
                );
                assert!(!lines[header_at + 1].contains("\x1b[48;5;236m"));
                if query.is_empty() {
                    assert!(selected_prefix(lines[header_at + 2]), "{frame}");
                    assert_eq!(
                        lines.iter().filter(|line| line.contains('┄')).count(),
                        1,
                        "{frame}"
                    );
                    assert!(
                        lines
                            .iter()
                            .any(|line| *line
                                == format!("  \x1b[2m{}\x1b[22m", "┄".repeat(width - 4))),
                        "{frame}"
                    );
                } else {
                    assert!(!frame.contains('┄'), "{frame}");
                    if query == "codex" {
                        assert!(lines[header_at + 2].contains("idle"), "{frame}");
                    } else {
                        assert!(frame.contains("No matching panes"), "{frame}");
                        assert!(lines[header_at + 2].trim().is_empty(), "{frame}");
                    }
                    assert_eq!(selected_prefix(lines[header_at + 2]), query == "codex");
                }
            }
            let plain = state.frame_width(width);
            assert_eq!(
                plain.lines().nth(header_at + 1).unwrap(),
                format!("  {}", "─".repeat(width - 4))
            );
            assert!(!plain.contains('\x1b'));
        }
    }
}

#[test]
fn inline_status_does_not_mark_generated_ellipsis_but_marks_real_ellipsis() {
    let mut state = ui();
    state.rows.truncate(1);
    state.rows[0].agent = "abcccccccccccccccc".into();
    state.query = "abcccccccccccccccc".into();
    let generated = state.terminal_frame(76, 15);
    assert!(!generated.contains("…\x1b[39m\x1b[24m"), "{generated}");

    state.rows[0].agent = "ab…".into();
    state.query = "…".into();
    let source = state.terminal_frame(76, 15);
    assert!(source.contains("\x1b[4m…\x1b[39m\x1b[24m"), "{source}");
}

#[test]
fn empty_search_keeps_width_dependent_headers_and_columns() {
    let mut state = ui();
    for width in [80, 109, 110, 150] {
        state.query = "Claude".into();
        let populated = state.terminal_frame(width, 15);
        state.query = "no-such-pane-or-workspace".into();
        let empty = state.terminal_frame(width, 15);
        let headers = |frame: &str| frame.split("\r\n").nth(2).unwrap().trim_start().to_owned();
        assert_eq!(
            headers(&empty),
            headers(&populated),
            "width={width}: {empty}"
        );
        assert!(empty.contains("No matching panes"), "{empty}");
        for label in ["Workspace", "Tab", "Agent/Pane Name"] {
            assert!(headers(&empty).contains(label), "width={width}: {empty}");
        }
        assert_eq!(headers(&empty).contains("Status"), width >= 110, "{empty}");
    }
}

#[test]
fn search_name_glyphs_have_accent_foreground_and_underline_with_status_intact() {
    let mut state = ui();
    state.query = "Claude".into();
    for width in [80, 150] {
        let frame = state.terminal_frame(width, 15);
        let selected = frame.lines().find(|line| selected_prefix(line)).unwrap();
        assert!(
            selected.contains("\x1b[38;2;180;190;254m\x1b[4mClaude\x1b[39m\x1b[24m")
                || selected.contains("\x1b[38;2;180;190;254m\x1b[4mC\x1b[39m\x1b[24m"),
            "width={width}: {selected}"
        );
        assert!(selected.contains("\x1b[48;5;236m"), "{selected}");
        assert!(
            selected.contains("\x1b[38;2;249;226;175mworking\x1b[39m"),
            "{selected}"
        );
        assert!(selected.ends_with("\x1b[0m"), "{selected}");
    }
    state.query = "Same".into();
    for width in [80, 150] {
        let frame = state.terminal_frame(width, 15);
        let unselected = frame
            .lines()
            .find(|line| {
                !selected_prefix(line)
                    && line.contains("\x1b[38;2;180;190;254m\x1b[4mSame\x1b[39m\x1b[24m")
            })
            .unwrap();
        assert!(!unselected.contains("\x1b[48;5;236m"), "{frame}");
    }
}

#[test]
fn search_workspace_and_tab_glyphs_have_accent_and_underline_in_both_layouts() {
    let mut state = ui();
    state
        .rows
        .retain(|row| row.id == "p-other" || row.id == "p-b");
    state.selected = Some("p-b".into());
    state.query = "Same".into();
    let marked_same = "\x1b[38;2;180;190;254m\x1b[4mSame\x1b[39m\x1b[24m";
    for width in [76, 160] {
        let frame = state.terminal_frame(width, 15);
        for (name, selected) in [("codex", false), ("Claude", true)] {
            let line = frame.lines().find(|line| line.contains(name)).unwrap();
            assert_eq!(selected_prefix(line), selected, "width={width}: {line}");
            let context = line.split(name).next().unwrap();
            assert_eq!(
                context.matches(marked_same).count(),
                2,
                "width={width}: {line}"
            );
        }
    }
}

#[test]
fn search_marks_leftmost_matches_in_each_displayed_field_without_marking_status() {
    let mut state = ui();
    state.rows.truncate(1);
    state.rows[0].workspace = "aAardvark".into();
    state.rows[0].tab = "aA tab".into();
    state.rows[0].agent = "aA agent".into();
    state.rows[0].pane = "aA pane".into();
    state.query = "aa".into();
    for width in [76, 160] {
        let frame = state.terminal_frame(width, 16);
        let plain_accent = without_name_accent(&frame);
        let line = plain_accent
            .lines()
            .find(|line| line.contains("ardvark"))
            .unwrap();
        assert!(line.contains("\x1b[4maA\x1b[24mardvark"), "{frame}");
        assert!(line.contains("\x1b[4maA\x1b[24m tab"), "{frame}");
        assert!(line.contains("\x1b[4maA\x1b[24m agent"), "{frame}");
        assert!(line.contains("(\x1b[4maA\x1b[24m"), "{frame}");
        if width == 160 {
            assert!(line.contains("\x1b[4maA\x1b[24m pane"), "{frame}");
        }
        assert!(!line.contains("\x1b[4mworking"), "{frame}");
        assert!(line.contains("\x1b[48;5;236m"), "{frame}");
    }
    state.query.clear();
    assert!(!state.terminal_frame(76, 16).contains("\x1b[4m"));
}

#[test]
fn search_marks_only_visible_matching_fields_and_clipped_glyphs() {
    let mut state = ui();
    state.rows.truncate(2);
    state.rows[0].workspace = "Wéé-long-workspace".into();
    state.rows[0].tab = "unmatched".into();
    state.rows[0].agent = "éé-long-agent".into();
    state.rows[0].pane = "not displayed".into();
    state.rows[1].workspace = "hidden".into();
    state.rows[1].tab = "hidden".into();
    state.rows[1].pane = "hidden".into();
    state.rows[1].agent = "hidden".into();
    state.query = "éé".into();
    assert_eq!(state.visible(), [0]);
    let frame = state.terminal_frame(40, 12);
    assert!(
        frame.contains("\x1b[38;2;180;190;254m\x1b[4méé\x1b[39m\x1b[24m"),
        "{frame}"
    );
    assert!(
        !frame.contains("hidden") && !frame.contains("\x1b[4munmatched"),
        "{frame}"
    );
    let narrow = state.terminal_frame(29, 12);
    assert!(!narrow.contains("workspace"), "{narrow}");
    assert_eq!(narrow.matches("\x1b[4m").count(), 2, "{narrow}");
    assert!(
        narrow.contains("\x1b[38;2;180;190;254m\x1b[4mé\x1b[39m\x1b[24m…"),
        "{narrow}"
    );
    assert_eq!(state.key(Key::Enter).as_deref(), Some("p-b"));
}

#[test]
fn search_marks_greedy_subsequence_not_later_occurrences() {
    let mut state = ui();
    state.rows.truncate(1);
    state.rows[0].workspace = "aabXx".into();
    state.rows[0].tab = "no match".into();
    state.rows[0].agent.clear();
    state.rows[0].pane = "aabXx".into();
    state.query = "ax".into();
    let frame = state.terminal_frame(120, 12);
    assert_eq!(
        without_name_accent(&frame)
            .matches("\x1b[4ma\x1b[24mab\x1b[4mX\x1b[24mx")
            .count(),
        2,
        "{frame}"
    );
    assert!(!frame.contains("\x1b[4mx"), "{frame}");
}

#[test]
fn search_marks_scrolled_selected_rows_but_not_hidden_pane_or_offscreen_rows() {
    let mut state = ui();
    state.query = "Same".into();
    let first = state.terminal_frame(120, 8);
    assert!(
        without_name_accent(&first).contains("\x1b[4mSame\x1b[24m"),
        "{first}"
    );
    assert!(!first.contains("An extremely long pane"), "{first}");
    state.selected = Some("p-a".into());
    let scrolled = state.terminal_frame(120, 8);
    assert!(
        without_name_accent(&scrolled).contains("\x1b[4mSame\x1b[24m"),
        "{scrolled}"
    );
    assert!(
        without_name_accent(&scrolled)
            .lines()
            .any(|line| line.contains("\x1b[48;5;236m") && line.contains("\x1b[4mSame\x1b[24m")),
        "{scrolled}"
    );

    state.rows[0].workspace = "Workshop".into();
    state.query = "Workshop".into();
    let context = state.terminal_frame(120, 16);
    assert!(
        without_name_accent(&context).contains("\x1b[4mWorkshop\x1b[24m"),
        "{context}"
    );
    assert!(
        context.contains("Claude") && !context.contains("(Same)"),
        "{context}"
    );
}

#[test]
fn search_and_keyboard_footer_share_table_extent_in_both_modes() {
    use ratatui::buffer::CellWidth;
    for width in [80, 109, 110, 150] {
        let mut state = ui();
        for mode in [Mode::Select, Mode::Search] {
            state.mode = mode;
            state.query = "界".repeat(100);
            let frame = state.terminal_frame(width, 15);
            let lines: Vec<_> = frame.split("\r\n").collect();
            let border = lines[1].cell_width() as usize;
            for line in [lines[0], lines[14]] {
                assert!(line.starts_with("  "), "{frame}");
                assert!(
                    without_status_ansi(line).cell_width() as usize <= border,
                    "{frame}"
                );
            }
            if width >= 20 {
                assert!(lines[0].starts_with("  Search:"), "{frame}");
            }
            assert!(!frame.contains("Filter:"), "{frame}");
        }
        state.mode = Mode::Select;
        state.query.clear();
        let frame = state.terminal_frame(width, 15);
        if width >= 24 {
            assert!(frame.starts_with("  Search: f to search"), "{frame}");
        }
        assert!(!frame.contains("Filter:"), "{frame}");
    }
}

#[test]
fn compact_popup_columns_grow_stepwise_without_losing_selection_or_status() {
    let mut state = ui();
    state.popup_size = Some((80, 15));
    let mut previous = [0; 3];
    for width in 80..=109 {
        let frame = state.terminal_frame(width, 15);
        let header = frame.split("\r\n").nth(2).unwrap();
        let positions =
            ["Workspace", "Tab", "Agent/Pane Name"].map(|label| header.find(label).unwrap());
        let widths = [
            positions[1] - positions[0] - 1,
            positions[2] - positions[1] - 1,
            width - 8 - (positions[2] - positions[0] - 2) - 2,
        ];
        assert_eq!(widths.iter().sum::<usize>(), width - 10, "{width}: {frame}");
        assert!(
            widths
                .iter()
                .zip(previous)
                .all(|(now, before)| *now >= before),
            "{width}: {widths:?} < {previous:?}"
        );
        if let Some(expected) = [(80, [26, 16, 28]), (104, [35, 24, 35]), (109, [37, 25, 37])]
            .into_iter()
            .find_map(|(at, expected)| (at == width).then_some(expected))
        {
            assert_eq!(widths, expected, "{frame}");
        }
        assert!(!header.contains("Status"), "{frame}");
        assert!(
            frame.lines().any(|line| selected_prefix(line)
                && line.contains("Claude")
                && line.contains("working")),
            "{frame}"
        );
        previous = widths;
    }
    let roomy = state.terminal_frame(110, 15);
    assert!(roomy.lines().nth(2).unwrap().contains("Status"), "{roomy}");
    assert!(
        roomy.lines().nth(2).unwrap().contains("Agent/Pane Name"),
        "{roomy}"
    );
    assert!(state
        .terminal_frame(79, 15)
        .contains("Crossroads needs minimum content size"));

    let selected = state.rows.iter_mut().find(|row| row.id == "p-b").unwrap();
    selected.workspace = "W".repeat(60);
    selected.tab = "T".repeat(60);
    selected.agent = "A".repeat(60);
    selected.status.clear();
    for (width, widths) in [(80, [26, 16, 28]), (104, [35, 24, 35]), (109, [37, 25, 37])] {
        let frame = state.terminal_frame(width, 15);
        let line = frame.lines().find(|line| selected_prefix(line)).unwrap();
        for (letter, cell_width) in [('W', widths[0]), ('T', widths[1]), ('A', widths[2])] {
            assert!(
                line.contains(&format!("{}…", letter.to_string().repeat(cell_width - 2))),
                "{width}: {line}"
            );
        }
    }
}

#[test]
fn popup_switches_roomy_columns_at_110_without_changing_header_rule() {
    let mut state = ui();
    state.popup_size = Some((80, 15));
    for width in [109, 110, 111] {
        let frame = state.terminal_frame(width, 20);
        let lines: Vec<_> = frame.split("\r\n").collect();
        let roomy = width >= 110;
        assert_eq!(lines.len(), 20, "{width}: {frame}");
        assert_eq!(lines[2].contains("Status"), roomy, "{width}: {frame}");
        assert_eq!(
            lines[3],
            format!("  \x1b[2m{}\x1b[22m", "─".repeat(width - 4)),
            "{width}: {frame}"
        );
        assert!(lines[2].contains("Agent/Pane Name"), "{width}: {frame}");
        assert!(
            lines.iter().any(|line| selected_prefix(line)
                && line.contains("Claude")
                && line.contains("working")),
            "{width}: {frame}"
        );
        let hint_rows = state.hint_rows(crate::keymap::Context::Select, width, 20);
        assert!(
            lines[20 - hint_rows].contains("j/↓: ↓pane · k/↑: ↑pane"),
            "{width}: {frame}"
        );
        assert!(lines[19].contains("?: keys"), "{width}: {frame}");
        assert_eq!(state.key(Key::Enter).as_deref(), Some("p-b"));
    }
    state.query = "codex".into();
    let filtered = state.terminal_frame(110, 20);
    assert!(
        filtered.lines().nth(2).unwrap().contains("Status"),
        "{filtered}"
    );
    assert!(
        filtered
            .lines()
            .any(|line| selected_prefix(line) && line.contains("codex") && line.contains("idle")),
        "{filtered}"
    );
    assert_eq!(state.key(Key::Enter).as_deref(), Some("p-other"));
}

#[test]
fn sixty_columns_allocate_workspace_tab_and_minimal_inline_agent_status() {
    let state = ui();
    let frame = state.terminal_frame(60, 15);
    let header = frame.split("\r\n").nth(2).unwrap();
    assert_eq!(
        ["Workspace", "Tab", "Agent/Pane"].map(|label| header.find(label).unwrap()),
        [4, 32, 45],
        "{frame}"
    );
    let selected = frame.lines().find(|line| selected_prefix(line)).unwrap();
    assert!(
        selected.contains("C \x1b[2m|\x1b[22m \x1b[38;2;249;226;175mworking\x1b[39m"),
        "{frame}"
    );
    assert!(!header.contains("Status"), "{frame}");
    assert!(
        frame
            .lines()
            .any(|line| line.contains("pane 3") && !line.contains('|')),
        "{frame}"
    );
    assert!(state.terminal_frame(30, 15).contains("Agent/Pane"));
    assert!(!state.terminal_frame(30, 15).contains("working"));
    let mut too_long = ui();
    too_long.rows[0].status = "busy_now".into();
    let frame = too_long.terminal_frame(60, 15);
    let selected = frame.lines().find(|line| selected_prefix(line)).unwrap();
    assert!(
        selected.contains("Claude") && !selected.contains("busy_now"),
        "{frame}"
    );
}

#[test]
fn compact_sixty_column_budget_preserves_workspace_and_status() {
    let state = ui();
    let frame = state.terminal_frame(60, 15);
    let header = frame.split("\r\n").nth(2).unwrap();
    assert_eq!(
        ["Workspace", "Tab", "Agent/Pane"].map(|s| header.find(s).unwrap()),
        [4, 32, 45],
        "{frame}"
    );
    assert!(
        frame
            .lines()
            .any(|line| line.contains("C \x1b[2m|") && line.contains("working")),
        "{frame}"
    );
    assert!(state.terminal_frame(40, 15).contains("Agent/Pane"));
    assert!(state.terminal_frame(150, 15).contains("Status"));
}

#[test]
fn header_rule_spans_table_width_and_is_omitted_at_short_heights() {
    let state = ui();
    let frame = state.terminal_frame(162, 36);
    let lines: Vec<_> = frame.split("\r\n").collect();
    assert!(lines[2].contains("Status"), "{frame}");
    assert_eq!(
        lines[3],
        format!("  \x1b[2m{}\x1b[22m", "─".repeat(158)),
        "{frame}"
    );
    for width in [80, 109, 162] {
        for height in [5, 6, 7, 8] {
            let frame = state.terminal_frame(width, height);
            assert_eq!(frame.split("\r\n").count(), height, "{frame}");
            assert_eq!(frame.contains("Agent/Pane Name"), height > 6, "{frame}");
            if height == 8 {
                assert_eq!(
                    frame.lines().nth(3).unwrap(),
                    format!("  \x1b[2m{}\x1b[22m", "─".repeat(width - 4)),
                    "{frame}"
                );
            } else {
                assert!(!frame.contains("\x1b[2m─"), "{frame}");
            }
        }
    }
}

#[test]
fn roomy_header_rule_is_dim_unselectable_and_respects_viewport_and_filter() {
    let mut state = ui();
    let frame = state.terminal_frame(150, 45);
    let lines: Vec<_> = frame.split("\r\n").collect();
    assert_eq!(lines.len(), 45);
    assert!(lines[2].contains("Status"), "{frame}");
    assert_eq!(
        lines[3],
        format!("  \x1b[2m{}\x1b[22m", "─".repeat(146)),
        "{frame}"
    );
    assert!(
        selected_prefix(lines[4]) && lines[4].contains("Claude"),
        "{frame}"
    );
    assert!(!lines[3].contains("\x1b[48;5;236m"), "{frame}");
    state.key(Key::Down);
    assert_eq!(state.selected.as_deref(), Some("p-a"));
    assert_eq!(state.key(Key::Enter).as_deref(), Some("p-a"));

    let mut state = ui();
    let short = state.terminal_frame(150, 5);
    assert!(!short.contains("Status") && !short.contains('┄'), "{short}");
    state.query = "codex".into();
    let filtered = state.terminal_frame(150, 12);
    let lines: Vec<_> = filtered.split("\r\n").collect();
    assert!(
        lines[3].contains('─') && lines[4].contains("codex"),
        "{filtered}"
    );
    assert_eq!(lines[3].matches('─').count(), 146, "{filtered}");
    assert!(!filtered.contains('┄'), "{filtered}");
    state.query = "no matching pane".into();
    let empty = state.terminal_frame(150, 12);
    assert!(
        empty.contains("No matching panes") && empty.contains("\x1b[2m─"),
        "{empty}"
    );

    let mut state = ui();
    state.key(Key::Down);
    let one_pane = state.terminal_frame(150, 9);
    let lines: Vec<_> = one_pane.split("\r\n").collect();
    assert!(lines[3].contains('─'), "{one_pane}");
    assert!(
        selected_prefix(lines[5]) && lines[5].contains("Same"),
        "{one_pane}"
    );
    assert!(one_pane.contains("Claude"), "{one_pane}");

    let mut state = ui();
    state.terminal_frame(150, 7);
    for _ in 0..4 {
        state.key(Key::Down);
        state.terminal_frame(150, 7);
    }
    let scrolled = state.terminal_frame(150, 7);
    assert!(
        scrolled
            .lines()
            .any(|line| selected_prefix(line) && line.contains("pane 1")),
        "{scrolled}"
    );
    assert!(!scrolled.contains('┄'), "{scrolled}");
}

#[test]
fn compact_status_shares_name_column_and_reclaims_workspace_width() {
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    snapshot["result"]["snapshot"]["workspaces"][1]["label"] =
        Value::from("Long workspace feature branch name");
    let state = Ui::new(rows(&snapshot.to_string(), Some("p-self"), 160).unwrap());
    let compact = state.frame_width(60);
    let header = compact.lines().nth(2).unwrap();
    assert!(
        header.contains("Workspace") && header.contains("Agent/Pane"),
        "{compact}"
    );
    assert!(!header.contains("Status"), "{compact}");
    assert!(
        compact
            .lines()
            .any(|line| line.contains("Long workspace") && line.contains("C | working")),
        "{compact}"
    );
    assert!(
        compact.lines().any(|line| line.contains("co… | idle")),
        "{compact}"
    );
    assert!(
        compact
            .lines()
            .any(|line| line.contains("pane 3") && !line.contains('|')),
        "{compact}"
    );
    let wide = state.frame_width(150);
    assert!(wide.lines().nth(2).unwrap().contains("Status"), "{wide}");
    assert!(
        wide.contains("Long workspace feature branch name"),
        "{wide}"
    );
    assert!(!wide.contains("Claude | working"), "{wide}");
}

#[test]
fn roomy_columns_allocate_workspace_tab_name_and_status_without_overflow() {
    use ratatui::buffer::CellWidth;
    for (width, expected) in [
        (110, [4, 48, 76, 94]),
        (139, [4, 60, 96, 123]),
        (150, [4, 65, 104, 134]),
    ] {
        let state = ui();
        let frame = state.terminal_frame(width, 15);
        let lines: Vec<_> = frame.split("\r\n").collect();
        let header = lines[2];
        let positions = ["Workspace", "Tab", "Agent/Pane Name", "Status"]
            .map(|label| header.find(label).expect("roomy column header"));
        assert_eq!(positions, expected, "{frame}");
        let selected = without_status_ansi(lines[4])
            .replace("\x1b[48;5;236m", "")
            .replace("\x1b[0m", "");
        assert!((selected.cell_width() as usize) < width, "{frame}");
        assert!(selected[expected[2]..].contains("Claude"), "{frame}");
        assert!(selected[expected[3]..].contains("working"), "{frame}");
    }
}

#[test]
fn inline_status_survives_search_name_expansion_and_truncation_without_escape_injection() {
    let mut state = ui();
    state.query = "suffix".into();
    let frame = state.frame_width(60);
    assert!(frame.contains("co… | idle"), "{frame}");
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    snapshot["result"]["snapshot"]["agents"][0]["agent_status"] = Value::from("working\u{1b}[31m");
    let state = Ui::new(rows(&snapshot.to_string(), Some("p-self"), 160).unwrap());
    let frame = state.terminal_frame(60, 15);
    assert!(!frame.contains("\u{1b}[31m"), "{frame}");
    assert!(!frame.contains("\u{1b}[38;2;249;226;175m"), "{frame}");
}

#[test]
fn status_rgb_only_on_status_and_selected_background_survives_fg_reset() {
    for width in [60, 150] {
        let state = ui();
        let frame = state.terminal_frame(width, 15);
        let selected = frame.lines().find(|line| selected_prefix(line)).unwrap();
        assert!(selected_prefix(selected), "{selected}");
        assert!(
            selected.contains("\u{1b}[38;2;249;226;175mworking\u{1b}[39m"),
            "{selected}"
        );
        assert!(selected.ends_with("\u{1b}[0m"), "{selected}");
        assert!(
            !selected.contains("\u{1b}[0mworking")
                && !selected.contains("\u{1b}[38;2;249;226;175mClaude"),
            "{selected}"
        );
        let idle = frame.lines().find(|line| line.contains("idle")).unwrap();
        assert!(
            idle.contains("\u{1b}[38;2;166;227;161midle\u{1b}[39m"),
            "{idle}"
        );
        assert!(!state.frame_width(width).contains('\u{1b}'));
    }
}

#[test]
fn compact_pipe_is_dim_only_between_unstyled_spaces() {
    let mut state = ui();
    let frame = state.terminal_frame(60, 15);
    let selected = frame.lines().find(|line| selected_prefix(line)).unwrap();
    assert!(selected.starts_with("  \x1b[48;5;236m> "), "{selected}");
    assert!(
        selected.contains("C \x1b[2m|\x1b[22m \x1b[38;2;249;226;175mworking\x1b[39m"),
        "{selected}"
    );
    assert!(selected.ends_with("\x1b[0m"), "{selected}");
    let idle = frame.lines().find(|line| line.contains("idle")).unwrap();
    assert!(
        idle.contains("co… \x1b[2m|\x1b[22m \x1b[38;2;166;227;161midle\x1b[39m"),
        "{idle}"
    );
    state.key(Key::Char('f'));
    state.query = "Claude".into();
    let filtered = state.terminal_frame(60, 15);
    assert_eq!(
        filtered.lines().next().unwrap(),
        format!(
            "  Search: Claude{}\x1b[7mMODE: PANES\x1b[27m",
            " ".repeat(31)
        )
    );
    assert!(
        without_match_marks(&filtered).contains("C \x1b[2m|\x1b[22m \x1b[38;2;249;226;175mworking")
    );
    let wide = state.terminal_frame(150, 15);
    assert!(wide.lines().nth(2).unwrap().contains("Status"), "{wide}");
    let wide_selected = wide
        .lines()
        .find(|line| selected_prefix(line) && line.contains("Claude"))
        .unwrap();
    assert!(
        !wide_selected.contains("\x1b[2m") && !wide_selected.contains('|'),
        "{wide_selected}"
    );
    assert!(
        wide_selected.contains("\x1b[38;2;249;226;175mworking\x1b[39m"),
        "{wide_selected}"
    );
}

#[test]
fn compact_selected_background_matches_horizontal_table_borders() {
    for (width, height) in [
        (60, 15),
        (76, 15),
        (40, 15),
        (109, 15),
        (110, 15),
        (119, 15),
        (120, 15),
        (137, 15),
        (138, 15),
        (139, 15),
        (150, 15),
        (60, 5),
        (40, 5),
        (138, 5),
    ] {
        let mut state = ui();
        if height == 5 {
            state.selected = Some("p-other".into());
        }
        let frame = state.terminal_frame(width, height);
        let lines: Vec<_> = frame.split("\r\n").collect();
        assert_eq!(lines.len(), height, "{frame}");
        let selected = lines.iter().find(|line| selected_prefix(line)).unwrap();
        let border: Vec<_> = lines[1]
            .chars()
            .enumerate()
            .filter_map(|(x, c)| (c == '─').then_some(x))
            .collect();
        assert!(!border.is_empty(), "{frame}");
        assert_eq!(border, (2..width - 2).collect::<Vec<_>>(), "{frame}");
        if height > 6 {
            let bottom: Vec<_> = lines
                [height - state.hint_rows(crate::keymap::Context::Select, width, height) - 1]
                .chars()
                .enumerate()
                .filter_map(|(x, c)| (c == '─').then_some(x))
                .collect();
            assert_eq!(border, bottom, "{frame}");
        }
        assert!(selected.starts_with("  \x1b[48;5;236m> "), "{selected:?}");
        assert!(selected.ends_with("\x1b[0m"), "{selected:?}");
        let painted = selected.strip_prefix("  \x1b[48;5;236m").unwrap();
        let painted = painted.strip_suffix("\x1b[0m").unwrap();
        let painted = without_status_ansi(painted)
            .replace("\x1b[2m", "")
            .replace("\x1b[22m", "");
        assert_eq!(
            (2..2 + painted.cell_width() as usize).collect::<Vec<_>>(),
            border,
            "{selected:?}"
        );
        let plain = without_status_ansi(selected)
            .replace("\x1b[48;5;236m", "")
            .replace("\x1b[2m", "")
            .replace("\x1b[22m", "")
            .replace("\x1b[0m", "");
        assert_eq!(
            plain.cell_width() as usize,
            2 + border.len(),
            "{selected:?}"
        );
        assert!(plain.starts_with("  > "), "{selected:?}");
        assert!(
            painted.ends_with(' '),
            "last painted cell should be blank: {selected:?}"
        );
        assert!(
            lines.iter().all(|line| {
                (without_status_ansi(line)
                    .replace("\x1b[48;5;236m", "")
                    .replace("\x1b[2m", "")
                    .replace("\x1b[22m", "")
                    .replace("\x1b[0m", "")
                    .cell_width() as usize)
                    < width
            }),
            "phantom terminal column: {frame}"
        );
        if height == 15 {
            let idle = lines.iter().find(|line| line.contains("idle")).unwrap();
            assert!(!idle.contains("\x1b[48;5;236m"), "{idle:?}");
            assert!(!without_status_ansi(idle).ends_with(' '), "{idle:?}");
            assert!(
                lines.iter().any(|line| line.starts_with("  \x1b[2m┄")),
                "{frame}"
            );
        }
    }
}

#[test]
fn status_palette_renders_all_known_and_unknown_values_in_both_layouts() {
    for (status, rgb) in [
        ("working", "249;226;175"),
        ("blocked", "243;139;168"),
        ("done", "148;226;213"),
        ("idle", "166;227;161"),
        ("other", "108;112;134"),
    ] {
        let mut state = ui();
        state.rows[0].status = status.into();
        for width in [60, 110, 150] {
            let frame = state.terminal_frame(width, 15);
            assert!(
                frame.contains(&format!("\x1b[38;2;{rgb}m{status}\x1b[39m")),
                "{frame}"
            );
        }
    }
}

#[test]
fn workspace_separators_are_single_dim_rows_only_between_visible_blocks() {
    for (width, height) in [(60, 15), (150, 45)] {
        let mut state = ui();
        let frame = state.terminal_frame(width, height);
        let lines: Vec<_> = frame.split("\r\n").collect();
        let separators: Vec<_> = lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.contains('┄'))
            .collect();
        assert_eq!(separators.len(), 1, "{frame}");
        let (at, line) = separators[separators.len() - 1];
        assert!(
            line.starts_with("  \x1b[2m┄") && line.ends_with("\x1b[22m"),
            "{frame}"
        );
        assert!(
            lines[at - 1].contains("pane 1")
                && lines[at + 1].contains(if width == 60 { "idle" } else { "codex" }),
            "{frame}"
        );
        assert!(!frame.contains('▏') && !frame.contains('│'), "{frame}");
        assert!(
            lines[1].starts_with("  ─")
                && lines
                    [height - state.hint_rows(crate::keymap::Context::Select, width, height) - 1]
                    .starts_with("  ─"),
            "{frame}"
        );
        state.query = "codex".into();
        let only = state.terminal_frame(width, height);
        assert_eq!(
            only.lines().filter(|line| line.contains('┄')).count(),
            0,
            "{only}"
        );
        assert!(!only.contains('▏'), "{only}");
        assert!(
            only.lines().any(|line| line.contains("Same")
                && line.contains(if width == 60 { "idle" } else { "codex" })),
            "{only}"
        );
    }
}

#[test]
fn workspace_separator_consumes_viewport_height_without_hiding_selection() {
    for (width, height, separators) in [(60, 10, 0), (60, 11, 1), (150, 10, 1)] {
        let mut state = ui();
        state.terminal_frame(width, height);
        for _ in 0..5 {
            state.key(Key::Down);
            state.terminal_frame(width, height);
        }
        let frame = state.terminal_frame(width, height);
        let lines: Vec<_> = frame.split("\r\n").collect();
        assert_eq!(lines.len(), height, "{frame}");
        assert!(
            lines.iter().any(|line| selected_prefix(line)
                && line.contains(if width == 60 { "idle" } else { "codex" })),
            "{frame}"
        );
        assert_eq!(
            frame.lines().filter(|line| line.contains('┄')).count(),
            separators,
            "{frame}"
        );
        assert_eq!(state.selected.as_deref(), Some("p-other"));
        let short = state.terminal_frame(width, 5);
        assert_eq!(short.split("\r\n").count(), 5, "{short}");
        assert!(
            short.lines().any(|line| selected_prefix(line)
                && line.contains("Same")
                && line.contains(if width == 60 { "idle" } else { "codex" })),
            "{short}"
        );
        assert!(!short.contains('┄'), "{short}");
        state.query = "codex".into();
        let filtered = state.terminal_frame(width, 5);
        assert!(
            !filtered.contains('┄')
                && filtered.contains(if width == 60 { "idle" } else { "codex" }),
            "{filtered}"
        );
    }
}

#[test]
fn outer_border_is_horizontal_and_workspace_rows_have_no_margin_marker() {
    use ratatui::buffer::CellWidth;
    for (width, height) in [(60, 15), (150, 45)] {
        let mut state = ui();
        for height in [5, height] {
            let frame = state.terminal_frame(width, height);
            let lines: Vec<_> = frame.split("\r\n").collect();
            assert_eq!(lines.len(), height, "{frame}");
            assert!(
                lines.iter().all(|line| without_status_ansi(line)
                    .replace("\x1b[48;5;236m", "")
                    .replace("\x1b[0m", "")
                    .replace("\x1b[2m", "")
                    .replace("\x1b[22m", "")
                    .cell_width()
                    < width as u16),
                "{frame}"
            );
            assert!(lines[1].starts_with("  ─"), "{frame}");
            if height > 6 {
                assert!(
                    lines[height
                        - state.hint_rows(crate::keymap::Context::Select, width, height)
                        - 1]
                    .starts_with("  ─"),
                    "{frame}"
                );
            }
            assert!(!frame.contains('│') && !frame.contains('├'), "{frame}");
            assert!(
                selected_prefix(lines[if height <= 6 { 2 } else { 4 }]),
                "{frame}"
            );
            if height > 6 {
                let codex = lines
                    .iter()
                    .position(|line| line.contains(if width == 60 { "idle" } else { "codex" }))
                    .unwrap();
                assert!(lines[codex].starts_with("    "), "{frame}");
                assert!(lines[codex].contains("Same"), "{frame}");
                assert_eq!(
                    frame.lines().filter(|line| line.contains('┄')).count(),
                    1,
                    "{frame}"
                );
            } else {
                assert!(!frame.contains('┄'), "{frame}");
            }
            assert!(!frame.contains('▏'), "{frame}");
        }
        state.query = "codex".into();
        let only = state.terminal_frame(width, height);
        assert!(!only.contains('▏'), "{only}");
        assert_eq!(
            only.lines().filter(|line| line.contains('┄')).count(),
            0,
            "{only}"
        );
        assert!(
            only.lines().any(|line| selected_prefix(line)
                && line.contains("Same")
                && line.contains(if width == 60 { "idle" } else { "codex" })
                && line.ends_with("\x1b[0m")),
            "{only}"
        );
    }
}

#[test]
fn roomy_workspace_column_shows_long_label_without_changing_compact_column() {
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    let label = "Long workspace feature branch name";
    snapshot["result"]["snapshot"]["workspaces"][1]["label"] = Value::from(label);
    let state = Ui::new(rows(&snapshot.to_string(), Some("p-self"), 160).unwrap());
    let wide = state.terminal_frame(150, 16);
    assert!(
        wide.lines()
            .any(|line| line.contains(label) && line.contains("Claude")),
        "{wide}"
    );
    let compact = state.terminal_frame(60, 16);
    assert!(!compact.contains(label), "{compact}");
    assert!(
        compact
            .lines()
            .any(|line| line.contains("Long workspace feature br…")
                && line.contains("C \x1b[2m|")
                && line.contains("working")),
        "{compact}"
    );
}

#[test]
fn compact_workspace_blocks_have_one_separator_and_preserve_navigation() {
    let mut state = ui();
    let frame = state.frame_width(60);
    assert_eq!(
        frame.lines().filter(|line| line.contains('┄')).count(),
        1,
        "{frame}"
    );
    let lines: Vec<_> = frame.lines().collect();
    let first = lines
        .iter()
        .position(|line| line.contains("Second") && line.contains("pane 1"))
        .unwrap();
    let next = lines.iter().position(|line| line.contains("idle")).unwrap();
    assert_eq!(next, first + 2, "{frame}");
    assert!(lines[first + 1].starts_with("  ┄"), "{frame}");
    assert_eq!(
        lines.len(),
        13 + state
            .hints(crate::keymap::Context::Select, 60, 2, false)
            .len(),
        "{frame}"
    );
    assert!(lines[next].starts_with("    "), "{frame}");
    assert!(
        lines[first].starts_with("  ") && !lines[first].contains('┄'),
        "{frame}"
    );
    assert!(lines[4].starts_with("  > "), "{frame}");

    let compact = state.terminal_frame(60, 15);
    let lines: Vec<_> = compact.split("\r\n").collect();
    assert_eq!(lines.len(), 15, "{compact}");
    assert_eq!(
        compact.lines().filter(|line| line.contains('┄')).count(),
        1,
        "{compact}"
    );
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("    ") && line.contains("idle")),
        "{compact}"
    );
    state.query = "pane".into();
    let filtered = state.terminal_frame(60, 15);
    let plain_filtered = without_match_marks(&filtered);
    let lines: Vec<_> = plain_filtered.split("\r\n").collect();
    let first = lines
        .iter()
        .position(|line| line.contains("pane 1"))
        .unwrap();
    let next = lines.iter().position(|line| line.contains("idle")).unwrap();
    assert_eq!(next, first + 2, "{filtered}");
    assert_eq!(
        filtered.lines().filter(|line| line.contains('┄')).count(),
        1,
        "{filtered}"
    );
    state.query = "codex".into();
    let only = state.terminal_frame(60, 15);
    assert!(!only.contains('┄') && !only.contains('▏'), "{only}");
    assert!(
        only.lines()
            .any(|line| selected_prefix(line) && line.contains("Same")),
        "{only}"
    );
    state.query.clear();

    state.key(Key::Right);
    state.key(Key::Right);
    assert_eq!(state.selected.as_deref(), Some("p-other"));
    let scrolled = state.terminal_frame(60, 10);
    assert_eq!(scrolled.split("\r\n").count(), 10, "{scrolled}");
    assert!(!scrolled.contains('▏'), "{scrolled}");
    assert!(
        scrolled.lines().any(|line| selected_prefix(line)
            && line.contains("idle")
            && line.ends_with("\x1b[0m")),
        "{scrolled}"
    );
    state.key(Key::Up);
    let previous = state.terminal_frame(60, 10);
    assert!(
        previous
            .lines()
            .any(|line| selected_prefix(line) && line.contains("pane 1")),
        "{previous}"
    );
    state.key(Key::Down);
    assert_eq!(state.key(Key::Enter).as_deref(), Some("p-other"));
}

#[test]
fn roomy_workspace_separator_is_one_physical_row() {
    use ratatui::buffer::CellWidth;
    let mut state = ui();
    let frame = state.terminal_frame(150, 20);
    let lines: Vec<_> = frame.split("\r\n").collect();
    let first = lines
        .iter()
        .position(|line| line.contains("Second") && line.contains("pane 1"))
        .unwrap();
    let second = lines
        .iter()
        .position(|line| line.contains("codex"))
        .unwrap();
    assert_eq!(second, first + 2, "{frame}");
    assert!(
        lines[second].starts_with("    ") && lines[second].contains("codex"),
        "{frame}"
    );
    assert!(lines[first + 1].starts_with("  \x1b[2m┄"), "{frame}");
    assert_eq!(
        frame.lines().filter(|line| line.contains('┄')).count(),
        1,
        "{frame}"
    );
    assert!(!lines[first].contains('┄'), "{frame}");
    assert!(lines[4].starts_with("  \x1b[48;5;236m> "), "{frame}");
    for line in &lines {
        let plain = without_status_ansi(line)
            .replace("\x1b[48;5;236m", "")
            .replace("\x1b[0m", "")
            .replace("\x1b[2m", "")
            .replace("\x1b[22m", "");
        assert!(plain.cell_width() < 150, "phantom column: {line:?}");
    }
    let plain = state.frame_width(150);
    assert_eq!(
        plain.lines().count(),
        13 + state
            .hints(crate::keymap::Context::Select, 150, 1, false)
            .len(),
        "{plain}"
    );
    assert!(!plain.contains('\x1b'), "{plain}");
    assert!(
        plain
            .lines()
            .any(|line| line.starts_with("    ") && line.contains("codex")),
        "{plain}"
    );
    state.query = "pane".into();
    let filtered = state.terminal_frame(150, 20);
    let plain_filtered = without_match_marks(&filtered);
    let lines: Vec<_> = plain_filtered.split("\r\n").collect();
    let first = lines
        .iter()
        .position(|line| line.contains("pane 1"))
        .unwrap();
    let second = lines
        .iter()
        .position(|line| line.contains("codex"))
        .unwrap();
    assert_eq!(second, first + 2, "{filtered}");
    assert!(lines[first + 1].starts_with("  \x1b[2m┄"), "{filtered}");
    state.query = "codex".into();
    let only = state.frame_width(150);
    assert!(!only.contains('▏'), "{only}");
    assert_eq!(
        only.lines().filter(|line| line.contains('┄')).count(),
        0,
        "{only}"
    );
    assert!(
        only.lines()
            .any(|line| line.contains("Same") && line.contains("codex")),
        "{only}"
    );
    state.query.clear();
    state.key(Key::Right);
    state.key(Key::Right);
    assert_eq!(state.selected.as_deref(), Some("p-other"));
    assert_eq!(state.key(Key::Enter).as_deref(), Some("p-other"));
}

#[test]
fn scrolling_across_roomy_workspace_border_keeps_selected_pane_visible() {
    let mut state = ui();
    let width = 150;
    let height = 10;
    state.terminal_frame(width, height);
    for _ in 0..5 {
        state.key(Key::Down);
        state.terminal_frame(width, height);
    }
    let frame = state.terminal_frame(width, height);
    let lines: Vec<_> = frame.split("\r\n").collect();
    assert_eq!(lines.len(), height, "{frame}");
    let selected = lines
        .iter()
        .position(|line| selected_prefix(line) && line.contains("codex"))
        .unwrap();
    assert!(selected > 4, "{frame}");
    assert!(lines[selected - 1].contains('┄'), "{frame}");
    assert!(lines[selected - 2].contains("pane 1"), "{frame}");
    assert!(lines[selected].starts_with("  \x1b[48;5;236m> "), "{frame}");
    assert!(lines[selected].ends_with("\x1b[0m"), "{frame}");
    assert_eq!(state.selected.as_deref(), Some("p-other"));
    let short = state.terminal_frame(width, 5);
    let lines: Vec<_> = short.split("\r\n").collect();
    assert_eq!(lines.len(), 5, "{short}");
    assert!(
        lines
            .iter()
            .any(|line| selected_prefix(line) && line.contains("Same") && line.contains("codex")),
        "{short}"
    );
    state.key(Key::Up);
    let back = state.terminal_frame(width, height);
    assert!(
        back.lines()
            .any(|line| line.starts_with("  \x1b[48;5;236m> ")
                && line.contains("Second")
                && line.contains("pane 1")),
        "{back}"
    );
    assert_eq!(state.key(Key::Enter).as_deref(), Some("p-second-tab"));
}

#[test]
fn viewport_start_inside_workspace_repeats_context_without_selecting_it() {
    for (width, height) in [(60, 15), (150, 45)] {
        let mut state = ui();
        // Keep offset one within bounds even in the taller viewport.
        for n in 0..40 {
            let mut row = ui().rows.pop().unwrap();
            row.id = format!("overflow-{n}");
            state.rows.push(row);
        }
        state.selected = Some("p-untitled".into());
        state.viewport_start.set(1);
        state.last_selected_at.set(Some(2));
        let frame = state.terminal_frame(width, height);
        let lines: Vec<_> = frame.split("\r\n").collect();
        assert_eq!(lines.len(), height, "{frame}");
        assert_eq!(state.viewport_start.get(), 1, "{frame}");
        assert!(
            lines[4].starts_with("    Same") && lines[4].contains("Same"),
            "{frame}"
        );
        assert!(
            selected_prefix(lines[5]) && lines[5].contains("pane 3"),
            "{frame}"
        );
        assert_eq!(
            frame.lines().filter(|line| line.contains('┄')).count(),
            1,
            "{frame}"
        );
        assert!(!frame.contains('▏'), "{frame}");
    }
}

#[test]
fn wide_workspace_glyph_does_not_add_a_phantom_terminal_column() {
    use ratatui::buffer::CellWidth;
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    snapshot["result"]["snapshot"]["workspaces"][1]["label"] = Value::from("↳ 界 (feature/demo)");
    let state = Ui::new(rows(&snapshot.to_string(), Some("p-self"), 160).unwrap());
    let frame = state.terminal_frame(76, 12);
    assert!(
        frame.contains("↳ 界 ("),
        "wide glyph acquired an extra cell: {frame}"
    );
    for line in frame.split("\r\n") {
        let plain = without_status_ansi(line)
            .replace("\x1b[48;5;236m", "")
            .replace("\x1b[0m", "")
            .replace("\x1b[2m", "")
            .replace("\x1b[22m", "");
        assert!(plain.cell_width() < 76, "phantom column: {plain:?}");
    }
}

#[test]
fn ordinary_workspace_label_with_link_marker_keeps_normal_separator() {
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    snapshot["result"]["snapshot"]["workspaces"][0]["label"] = Value::from("↳ Ordinary");
    let state = Ui::new(rows(&snapshot.to_string(), Some("p-self"), 150).unwrap());
    for width in [60, 150] {
        for frame in [state.frame_width(width), state.terminal_frame(width, 20)] {
            let (dim, reset) = if frame.contains('\x1b') {
                ("\x1b[2m", "\x1b[22m")
            } else {
                ("", "")
            };
            let expected = format!("  {dim}{}{reset}", "┄".repeat(width - 4));
            let rule = frame.lines().rfind(|line| line.contains('┄')).unwrap();
            assert_eq!(rule, expected, "{frame}");
            assert!(frame.contains("↳ Ordinary"), "{frame}");
        }
    }
}

#[cfg(unix)]
#[test]
fn duplicate_linked_entries_mark_workspace_once_and_indent_its_separator() {
    use ratatui::buffer::CellWidth;
    use std::os::unix::fs::PermissionsExt;
    let fake = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-duplicate-{}", std::process::id()));
    let response = serde_json::json!({"result":{"type":"worktree_list","worktrees":[
        {"open_workspace_id":"w2","is_linked_worktree":true,"branch":"feature/demo"},
        {"open_workspace_id":"w2","is_linked_worktree":true,"branch":"feature/demo"}
    ]}});
    std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' '{}'\n", response)).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut items = rows(SNAPSHOT, Some("p-self"), 120).unwrap();
    annotate_worktrees(&mut items, fake.as_os_str(), false);
    std::fs::remove_file(fake).unwrap();

    for row in items.iter().filter(|row| row.workspace_id == "w2") {
        assert_eq!(row.workspace, "↳ Same (feature/demo)");
    }
    let mut state = Ui::new(items);
    for width in [60, 150] {
        let rule_width = width - 4;
        for frame in [state.frame_width(width), state.terminal_frame(width, 20)] {
            let (dim, reset) = if frame.contains('\x1b') {
                ("\x1b[2m", "\x1b[22m")
            } else {
                ("", "")
            };
            let expected = format!("      {dim}{}{reset}", "┄".repeat(rule_width - 4));
            // The header stays full width; only the rule before the linked row is inset.
            let separators: Vec<_> = frame.lines().filter(|line| line.contains('┄')).collect();
            let linked_rule = separators.last().unwrap();
            let linked_row = frame.lines().find(|line| line.contains("↳ Same")).unwrap();
            let arrow_col = linked_row
                .split_once('↳')
                .unwrap()
                .0
                .replace("\x1b[48;5;236m", "")
                .cell_width();
            let rule_col = linked_rule
                .split_once('┄')
                .unwrap()
                .0
                .replace(dim, "")
                .cell_width();
            assert_eq!(rule_col, arrow_col + "↳ ".cell_width(), "{frame}");
            assert_eq!(
                linked_rule.replace(dim, "").replace(reset, "").cell_width(),
                (width - 2) as u16,
                "{frame}"
            );
            assert!(!linked_rule.contains('↳'), "{frame}");
            assert_eq!(*linked_rule, expected, "{frame}");
            assert_eq!(
                frame.lines().nth(3).unwrap(),
                format!("  {dim}{}{reset}", "─".repeat(rule_width)),
                "{frame}"
            );
            assert_eq!(separators.len(), 1);
            assert_eq!(frame.matches("↳ Same").count(), 1, "{frame}");
            assert!(
                frame.lines().any(|line| line.contains("↳ Same")
                    && line.contains(if width == 60 { "idle" } else { "codex" })),
                "{frame}"
            );
        }
        state.query = "pane".into();
        let filtered = state.terminal_frame(width, 20);
        assert!(
            filtered
                .lines()
                .any(|line| line.starts_with("      \x1b[2m┄")),
            "{filtered}"
        );
        state.query = "codex".into();
        let only = state.terminal_frame(width, 20);
        assert_eq!(
            only.lines().filter(|line| line.contains('┄')).count(),
            0,
            "{only}"
        );
        state.query.clear();
        // Start each layout's jump from the source, not the previous layout's linked block.
        state.selected = state.rows.first().map(|row| row.id.clone());
        state.key(Key::Tab);
        assert_eq!(state.selected.as_deref(), Some("p-other"));
        let scrolled = state.terminal_frame(width, if width == 60 { 11 } else { 10 });
        assert!(
            scrolled
                .lines()
                .any(|line| line.starts_with("      \x1b[2m┄")),
            "{scrolled}"
        );
        assert!(
            scrolled.lines().any(|line| selected_prefix(line)
                && line.contains(if width == 60 { "idle" } else { "codex" })),
            "{scrolled}"
        );
        assert_eq!(state.key(Key::Enter).as_deref(), Some("p-other"));
    }
}

#[test]
fn four_columns_deduplicate_context_and_repeat_it_at_viewport_and_filter_start() {
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    snapshot["result"]["snapshot"]["workspaces"][0]["label"] = Value::from("Studio");
    snapshot["result"]["snapshot"]["workspaces"][1]["label"] = Value::from("Workshop");
    snapshot["result"]["snapshot"]["tabs"][0]["label"] = Value::from("Ops");
    snapshot["result"]["snapshot"]["tabs"][1]["label"] = Value::from("Backend");
    let mut state = Ui::new(rows(&snapshot.to_string(), Some("p-self"), 160).unwrap());
    for width in [76, 140] {
        let frame = state.terminal_frame(width, 16);
        assert!(
            frame.contains("Workspace")
                && frame.contains("Tab")
                && frame.contains("Agent/Pane Name")
                && frame.lines().nth(2).unwrap().contains("Status") == (width == 140),
            "{frame}"
        );
        assert!(
            !frame.contains("Pane ID")
                && !frame.contains("p-b")
                && !frame.contains("p-a")
                && !frame.contains("W1/T1")
                && !frame.contains("popup"),
            "{frame}"
        );
        assert_eq!(frame.matches("Workshop").count(), 1, "{frame}");
        assert_eq!(frame.matches("Backend").count(), 1, "{frame}");
        assert_eq!(frame.matches("Studio").count(), 1, "{frame}");
        assert!(
            frame.lines().any(|line| line.contains("Workshop")
                && line.contains("Backend")
                && line.contains("Claude")
                && line.contains("working")),
            "{frame}"
        );
        assert!(
            frame.lines().any(|line| line.contains("Same")
                && !line.contains("working")
                && !line.contains("Backend")),
            "{frame}"
        );
        assert!(
            frame.lines().all(|line| without_status_ansi(line)
                .replace("\x1b[48;5;236m", "")
                .replace("\x1b[0m", "")
                .replace("\x1b[2m", "")
                .replace("\x1b[22m", "")
                .chars()
                .count()
                < width),
            "{frame}"
        );
        state.selected = Some("p-a".into());
        let scrolled = state.terminal_frame(width, 7);
        assert!(
            scrolled.lines().any(|line| line.contains("Workshop")
                && line.contains("Backend")
                && (line.contains("Claude") || line.contains("Same")))
                && scrolled
                    .lines()
                    .any(|line| selected_prefix(line) && line.contains("Same")),
            "{scrolled}"
        );
        assert!(!scrolled.contains("p-a"), "{scrolled}");
        state.query = "pane 3".into();
        let filtered = state.terminal_frame(width, 16);
        assert!(
            filtered.lines().any(|line| line.contains("Workshop")
                && line.contains("Backend")
                && line.contains("pane 3")),
            "{filtered}"
        );
        assert!(
            !filtered.contains("Claude") && !filtered.contains("p-untitled"),
            "{filtered}"
        );
        state.query.clear();
        state.selected = Some("p-b".into());
        state.viewport_start.set(0);
        state.last_selected_at.set(None);
    }
}

#[test]
fn ratatui_table_has_headers_border_and_full_row_selection() {
    let state = ui();
    let frame = state.terminal_frame(76, 12);
    assert!(
        frame.contains("Workspace")
            && frame.contains("Tab")
            && frame.contains("Agent/Pane Name")
            && !frame.lines().nth(2).unwrap().contains("Status"),
        "{frame}"
    );
    assert!(frame.lines().nth(1).unwrap().starts_with("  ─"), "{frame}");
    assert!(
        frame
            .lines()
            .nth(12 - state.hint_rows(crate::keymap::Context::Select, 76, 12) - 1)
            .unwrap()
            .starts_with("  ─"),
        "{frame}"
    );
    assert!(
        frame.contains("\x1b[48;5;236m")
            && frame.lines().any(|line| selected_prefix(line)
                && line.contains("Claude")
                && line.ends_with("\x1b[0m")),
        "{frame}"
    );
    assert!(
        !frame.contains("p-b") && !frame.contains("Pane ID"),
        "{frame}"
    );
}

#[test]
fn compact_layouts_keep_visible_context_and_inline_status() {
    let mut state = ui();
    for width in [76, 109] {
        let frame = state.terminal_frame(width, 20);
        assert!(
            frame.contains("Workspace")
                && frame.contains("Tab")
                && frame.contains("Agent/Pane Name")
                && !frame.lines().nth(2).unwrap().contains("Status"),
            "{frame}"
        );
        assert!(
            frame.lines().any(|line| selected_prefix(line)
                && line.contains("Claude")
                && line.contains("working")),
            "{frame}"
        );
        assert!(
            frame
                .lines()
                .any(|line| line.contains("codex") && line.contains("idle")),
            "{frame}"
        );
        assert!(
            !frame.contains("p-b") && !frame.contains("W1/T1") && !frame.contains(" / T"),
            "{frame}"
        );
    }
    assert!(!state.frame_width(76).contains('\x1b'));
    state.query = "Second".into();
    let filtered = state.terminal_frame(120, 20);
    assert!(
        filtered
            .lines()
            .any(|line| line.contains("Second") && line.contains("pane 1")),
        "{filtered}"
    );
    assert!(
        !filtered.contains("Claude") && !filtered.contains("Backend"),
        "{filtered}"
    );
}

#[test]
fn compact_status_uses_spare_columns_but_yields_to_name() {
    let state = ui();
    let roomy = state.terminal_frame(76, 20);
    assert!(
        roomy
            .lines()
            .any(|line| line.contains("Claude") && line.contains("working")),
        "{roomy}"
    );
    assert!(
        roomy
            .lines()
            .any(|line| line.contains("codex") && line.contains("idle")),
        "{roomy}"
    );
    assert!(
        roomy.lines().any(|line| line.contains("Same")
            && !line.contains("idle")
            && !line.contains("Claude")),
        "{roomy}"
    );
    let constrained = state.terminal_frame(29, 20);
    assert!(
        constrained.contains("Claude")
            && !constrained.contains("Status")
            && !constrained.contains("working"),
        "{constrained}"
    );
    assert!(!constrained.contains("p-b"), "{constrained}");
}

#[test]
fn table_block_uses_nearly_full_width_without_moving_chrome() {
    for width in [40, 86, 96, 109, 110, 119, 120, 137, 138, 140] {
        let state = ui();
        let frame = state.terminal_frame(width, 16);
        let lines: Vec<_> = frame.split("\r\n").collect();
        assert_eq!(
            lines[0],
            format!(
                "  Search: f to search{}\x1b[7mMODE: PANES\x1b[27m",
                " ".repeat(width - 34)
            )
        );
        assert!(
            lines[15]
                == state
                    .hints(
                        crate::keymap::Context::Select,
                        width,
                        state.hint_rows(crate::keymap::Context::Select, width, 16),
                        true
                    )
                    .last()
                    .unwrap(),
            "{frame}"
        );
        assert!(lines[1].starts_with("  ─"), "{frame}");
        assert!(frame.lines().any(|line| line.contains("Claude")), "{frame}");
        assert_eq!(lines[1].chars().count(), width - 2, "{frame}");
        assert!(
            lines[16 - state.hint_rows(crate::keymap::Context::Select, width, 16) - 1]
                .starts_with("  ─"),
            "{frame}"
        );
    }
}

#[test]
fn scrolled_context_stays_on_selected_row_in_short_view() {
    let mut state = ui();
    for _ in 0..5 {
        state.key(Key::Down);
    }
    for width in [86, 109, 110, 119, 120, 137, 138, 140] {
        let frame = state.terminal_frame(width, 5);
        let lines: Vec<_> = frame.split("\r\n").collect();
        assert_eq!(lines.len(), 5, "{frame}");
        assert!(
            lines[4]
                == state
                    .hints(
                        crate::keymap::Context::Select,
                        width,
                        state.hint_rows(crate::keymap::Context::Select, width, 5),
                        true
                    )
                    .last()
                    .unwrap(),
            "{frame}"
        );
        assert!(lines[1].starts_with("  ─"), "{frame}");
        assert!(
            lines.iter().any(|line| selected_prefix(line)
                && line.ends_with("\x1b[0m")
                && line.contains("codex")
                && line.contains("Same")),
            "{frame}"
        );
        assert!(!frame.contains("p-other"), "{frame}");
    }
}

#[test]
fn long_names_clip_within_wide_table_without_losing_status() {
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    snapshot["result"]["snapshot"]["agents"][0]["display_agent"] = Value::from("A".repeat(200));
    for width in [86, 110, 140] {
        let state = Ui::new(rows(&snapshot.to_string(), Some("p-self"), width).unwrap());
        let frame = state.terminal_frame(width, 8);
        let line = frame
            .split("\r\n")
            .find(|line| selected_prefix(line))
            .unwrap();
        let plain = without_status_ansi(line)
            .replace("\x1b[48;5;236m", "")
            .replace("\x1b[0m", "")
            .replace("\x1b[2m", "")
            .replace("\x1b[22m", "");
        assert!(plain.starts_with("  > "), "{frame}");
        assert!(plain.contains('A'), "{frame}");
        assert!(plain.contains('…'), "{frame}");
        assert!(
            plain.chars().count() < width && plain.contains("working"),
            "{frame}"
        );
        assert!(!plain.contains("p-b"), "{frame}");
    }
}

#[test]
fn wide_scroll_repeats_context_on_selected_row_in_short_viewport() {
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    let panes = snapshot["result"]["snapshot"]["panes"]
        .as_array_mut()
        .unwrap();
    for n in 0..12 {
        panes.push(serde_json::json!({"pane_id": format!("p-extra-{n}"), "workspace_id": "w1", "tab_id": "t1", "label": "filler"}));
    }
    let mut state = Ui::new(rows(&snapshot.to_string(), Some("p-self"), 160).unwrap());
    state.selected = Some("p-extra-11".into());
    let frame = state.terminal_frame(109, 5);
    let lines: Vec<_> = frame.split("\r\n").collect();
    assert_eq!(lines.len(), 5, "{frame}");
    assert!(lines[1].starts_with("  ─"), "{frame}");
    assert!(
        lines
            .iter()
            .any(|line| selected_prefix(line) && line.contains("Same") && line.contains("filler")),
        "{frame}"
    );
    assert_eq!(state.selected.as_deref(), Some("p-extra-11"));
    state.selected = Some("p-second-tab".into());
    let other = state.terminal_frame(109, 5);
    assert!(
        other
            .lines()
            .any(|line| line.contains("Second") && line.contains("pane 1")),
        "{other}"
    );
    assert!(
        !other.contains("filler") && !other.contains("p-second-tab"),
        "{other}"
    );
}

#[test]
fn wide_scroll_shows_only_current_tab_context_without_group_rows() {
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    snapshot["result"]["snapshot"]["panes"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"pane_id": "p-second-2", "workspace_id": "w1", "tab_id": "t3", "label": "Second pane"}));
    let mut state = Ui::new(rows(&snapshot.to_string(), Some("p-self"), 160).unwrap());
    for (id, height) in [("p-second-tab", 7), ("p-second-2", 8)] {
        state.selected = Some(id.into());
        let frame = state.terminal_frame(120, height);
        let lines: Vec<_> = frame.split("\r\n").collect();
        assert!(lines.len() <= height, "{frame}");
        assert!(lines[1].starts_with("  ─"), "{frame}");
        assert!(
            !frame.contains(" / T") && !frame.contains("p-second"),
            "{frame}"
        );
        assert!(
            frame.lines().any(|line| selected_prefix(line)
                && line.contains("Second")
                && line.contains("pane")),
            "{frame}"
        );
        assert_eq!(state.selected.as_deref(), Some(id));
    }
}

#[test]
fn down_moves_marker_until_viewport_bottom_before_scrolling() {
    for (width, height) in [(76, 5), (120, 6)] {
        let mut state = ui();
        state.terminal_frame(width, height);
        state.key(Key::Down);
        let moved = state.terminal_frame(width, height);
        let lines: Vec<_> = moved.split("\r\n").collect();
        assert!(
            lines.iter().any(|line| line.contains("Claude")) == (height > 5),
            "{moved}"
        );
        assert!(
            lines
                .iter()
                .any(|line| selected_prefix(line) && line.contains("Same")),
            "{moved}"
        );
    }
    // Keep the same pane-row budget with the additional complete footer line.
    for (width, height) in [(76, 11), (120, 12)] {
        let mut state = ui();
        let initial = state.terminal_frame(width, height);
        assert!(
            initial
                .split("\r\n")
                .any(|line| selected_prefix(line) && line.contains("Claude")),
            "{initial}"
        );
        state.key(Key::Down);
        let next = state.terminal_frame(width, height);
        let lines: Vec<_> = next.split("\r\n").collect();
        assert!(lines.iter().any(|line| line.contains("Claude")), "{next}");
        assert!(
            lines
                .iter()
                .any(|line| selected_prefix(line) && line.contains("Same")),
            "{next}"
        );
        state.key(Key::Down);
        let third = state.terminal_frame(width, height);
        let lines: Vec<_> = third.split("\r\n").collect();
        assert!(lines.iter().any(|line| line.contains("Claude")), "{third}");
        assert!(
            lines
                .iter()
                .any(|line| selected_prefix(line) && line.contains("pane 3")),
            "{third}"
        );
        state.key(Key::Down);
        let fourth = state.terminal_frame(width, height);
        let lines: Vec<_> = fourth.split("\r\n").collect();
        assert!(lines.iter().any(|line| line.contains("Claude")), "{fourth}");
        assert!(
            lines
                .iter()
                .any(|line| selected_prefix(line) && line.contains("pane 4")),
            "{fourth}"
        );
        for _ in 0..2 {
            state.key(Key::Down);
            state.terminal_frame(width, height);
        }
        let scrolled = state.terminal_frame(width, height);
        assert!(
            scrolled.contains("> ") && scrolled.contains("codex"),
            "{scrolled}"
        );
        assert!(
            !scrolled.contains("Claude") && !scrolled.contains("p-other"),
            "{scrolled}"
        );
        assert_eq!(scrolled.split("\r\n").count(), height, "{scrolled}");
    }
}

#[test]
fn moving_up_inside_scrolled_window_does_not_jump_to_first_row() {
    for (width, height) in [(76, 6), (120, 7)] {
        let mut state = ui();
        state.terminal_frame(width, height);
        for _ in 0..3 {
            state.key(Key::Down);
            state.terminal_frame(width, height);
        }
        let before = state.terminal_frame(width, height);
        assert!(!before.contains("Claude"), "{before}");
        state.key(Key::Up);
        let after = state.terminal_frame(width, height);
        assert!(!after.contains("Claude"), "{after}");
        assert!(after.contains("> ") && after.contains("pane 3"), "{after}");
        assert_eq!(after.split("\r\n").count(), height);
    }
}

#[test]
fn crossing_tab_keeps_visible_rows_until_viewport_is_full() {
    let mut state = ui();
    state.terminal_frame(120, 12);
    for _ in 0..4 {
        state.key(Key::Down);
        state.terminal_frame(120, 12);
    }
    let frame = state.terminal_frame(120, 12);
    let lines: Vec<_> = frame.split("\r\n").collect();
    assert!(lines[1].starts_with("  ─"), "{frame}");
    assert!(
        frame.contains("Same") && frame.contains("Second"),
        "{frame}"
    );
    assert!(
        frame.contains("pane 4") && frame.contains("Same"),
        "{frame}"
    );
    assert!(
        frame.lines().any(|line| selected_prefix(line)
            && line.contains("Second")
            && line.contains("pane 1")),
        "{frame}"
    );
}

#[test]
fn scrolling_across_tab_keeps_last_old_pane_until_new_row_needs_room() {
    let mut state = ui();
    for (width, height) in [(76, 9), (120, 10)] {
        state.viewport_start.set(0);
        state.selected = Some("p-b".into());
        state.terminal_frame(width, height);
        for _ in 0..3 {
            state.key(Key::Down);
            state.terminal_frame(width, height);
        }
        assert_eq!(state.selected.as_deref(), Some("p-untitled-2"));
        state.key(Key::Down);
        let frame = state.terminal_frame(width, height);
        assert!(frame.contains("pane 4"), "{frame}");
        assert!(
            frame.lines().any(|line| selected_prefix(line)
                && line.contains("Second")
                && line.contains("pane 1")),
            "{frame}"
        );
        assert!(
            !frame.contains("p-second-tab") && !frame.contains(" / T"),
            "{frame}"
        );
        assert_eq!(frame.split("\r\n").count(), height, "{frame}");
        for _ in 0..4 {
            state.key(Key::Up);
            state.terminal_frame(width, height);
        }
        let top = state.terminal_frame(width, height);
        assert!(top.contains("> ") && top.contains("Claude"), "{top}");
        state.key(Key::Down);
        let again = state.terminal_frame(width, height);
        assert!(
            again.contains("Claude") && again.contains("Same"),
            "{again}"
        );
    }
}

#[test]
fn tall_filled_viewport_scrolls_one_pane_per_down_and_resets_after_up() {
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    for n in 0..12 {
        snapshot["result"]["snapshot"]["panes"].as_array_mut().unwrap().push(serde_json::json!({"pane_id": format!("p-extra-{n}"), "workspace_id": "w1", "tab_id": "t1", "label": "filler"}));
    }
    for (width, height) in [(76, 10), (120, 11)] {
        let mut state = Ui::new(rows(&snapshot.to_string(), Some("p-self"), 160).unwrap());
        state.terminal_frame(width, height);
        let mut previous_first = 0;
        for step in 1..13 {
            state.key(Key::Down);
            let frame = state.terminal_frame(width, height);
            let first = state.viewport_start.get();
            assert!(first <= previous_first + 1, "step {step}: {frame}");
            previous_first = first;
            assert!(
                frame.contains("> ")
                    && frame.contains("Same")
                    && frame.split("\r\n").count() == height
                    && !frame.contains("p-extra"),
                "{frame}"
            );
        }
        assert!(previous_first > 0);
        for _ in 0..12 {
            state.key(Key::Up);
            state.terminal_frame(width, height);
        }
        let top = state.terminal_frame(width, height);
        assert!(top.contains("> ") && top.contains("Claude"), "{top}");
        state.key(Key::Down);
        assert!(state.terminal_frame(width, height).contains("Claude"));
    }
}

#[test]
fn hidden_pane_match_reveals_name_and_tiny_width_keeps_marker() {
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    snapshot["result"]["snapshot"]["panes"][2]["label"] = Value::from("Hidden Needle");
    let mut state = Ui::new(rows(&snapshot.to_string(), Some("p-self"), 160).unwrap());
    state.query = "Needle".into();
    let frame = state.terminal_frame(120, 20);
    let plain = without_match_marks(&frame);
    assert!(
        plain.contains("Claude (Hidden Nee…")
            && frame.contains("working")
            && frame.lines().nth(2).unwrap().contains("Status"),
        "{frame}"
    );
    let compact_boundary = state.terminal_frame(109, 20);
    assert!(
        without_match_marks(&compact_boundary).contains("Claude (Hidden Needle)")
            && compact_boundary.contains("working"),
        "{compact_boundary}"
    );
    let compact = state.terminal_frame(76, 20);
    assert!(
        without_match_marks(&compact).contains("Claude (Hidde… \x1b[2m|\x1b[22m "),
        "{compact}"
    );
    let tiny = state.terminal_frame(16, 5);
    assert!(tiny.contains("> ") && !tiny.contains("p-b"), "{tiny}");
    assert!(
        tiny.split("\r\n").all(|line| line
            .replace("\x1b[7m", "")
            .replace("\x1b[27m", "")
            .replace("\x1b[48;5;236m", "")
            .replace("\x1b[0m", "")
            .replace("\x1b[2m", "")
            .replace("\x1b[22m", "")
            .replace("\x1b[4m", "")
            .replace("\x1b[24m", "")
            .chars()
            .count()
            <= 15),
        "{tiny}"
    );
}
