use super::test_support::*;
use crate::input::Key;
use crate::selection::Ui;
use crate::topology::{annotate_worktrees, rows};
use serde_json::Value;

#[test]
fn snapshot_repository_uses_only_unique_explicit_workspace_worktree_identity() {
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    for (worktree, expected) in [
        (
            serde_json::json!({"repo_key":"key", "repo_name":"Repo\tname"}),
            Some(("key", "Repo name")),
        ),
        (
            serde_json::json!({"repo_name":"Repo", "repo_root":"/private/repo"}),
            None,
        ),
        (
            serde_json::json!({"repo_key":"key", "repo_name":" \n"}),
            None,
        ),
        (Value::Null, None),
    ] {
        snapshot["result"]["snapshot"]["workspaces"][1]["worktree"] = worktree;
        let items = rows(&snapshot.to_string(), None, 160).unwrap();
        let metadata = &items.iter().find(|r| r.id == "p-b").unwrap().agent_metadata;
        assert_eq!(
            metadata
                .repository
                .as_ref()
                .map(|(key, name)| (key.as_str(), name.as_str())),
            expected
        );
        assert!(metadata.branch.is_none());
    }
    snapshot["result"]["snapshot"]["workspaces"][1]["worktree"] =
        serde_json::json!({"repo_key":"key", "repo_name":"Repo"});
    let duplicate = snapshot["result"]["snapshot"]["workspaces"][1].clone();
    snapshot["result"]["snapshot"]["workspaces"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    assert!(rows(&snapshot.to_string(), None, 160)
        .unwrap()
        .iter()
        .find(|r| r.id == "p-b")
        .unwrap()
        .agent_metadata
        .repository
        .is_none());
}

#[cfg(unix)]
#[test]
fn worktree_metadata_is_optional_unique_and_does_not_change_select_or_queries() {
    use std::os::unix::fs::PermissionsExt;
    let fake = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-metadata-{}", std::process::id()));
    let log = fake.with_extension("calls");
    std::fs::write(&log, "").unwrap();
    let entry = serde_json::json!({"open_workspace_id":"w1", "branch":"metadata\nbranch", "is_linked_worktree":false,"is_detached":false,"is_prunable":false});
    let source = serde_json::json!({"repo_key":"key", "repo_name":"Metadata\tRepo", "repo_root":"/private/never-infer"});
    for (entries, source, repository, branch) in [
        (
            vec![entry.clone()],
            source.clone(),
            Some(("key", "Metadata Repo")),
            Some("metadata branch"),
        ),
        (
            vec![entry.clone(), entry.clone()],
            source.clone(),
            None,
            None,
        ),
        (
            vec![serde_json::json!({"open_workspace_id":"w1", "branch":"main","is_detached":true})],
            source.clone(),
            Some(("key", "Metadata Repo")),
            None,
        ),
        (
            vec![serde_json::json!({"open_workspace_id":"w1", "branch":"main","is_prunable":true})],
            source.clone(),
            None,
            None,
        ),
        (
            vec![serde_json::json!({"open_workspace_id":"absent", "branch":"main"})],
            source.clone(),
            None,
            None,
        ),
        (
            vec![entry.clone()],
            serde_json::json!({"repo_root":"/private/never-infer"}),
            None,
            Some("metadata branch"),
        ),
        (
            vec![serde_json::json!({"open_workspace_id":"w1", "branch":" \t"})],
            source.clone(),
            Some(("key", "Metadata Repo")),
            None,
        ),
        (vec![], source, None, None),
    ] {
        let response = serde_json::json!({"result":{"type":"worktree_list", "source":source, "worktrees":entries}});
        std::fs::write(
            &fake,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nprintf '%s\\n' '{}'\n",
                log.display(),
                response
            ),
        )
        .unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut items = rows(SNAPSHOT, Some("p-self"), 160).unwrap();
        annotate_worktrees(&mut items, fake.as_os_str(), false);
        let metadata = &items.iter().find(|r| r.id == "p-b").unwrap().agent_metadata;
        assert_eq!(
            metadata
                .repository
                .as_ref()
                .map(|(key, name)| (key.as_str(), name.as_str())),
            repository
        );
        assert_eq!(metadata.branch.as_deref(), branch);
        let mut state = Ui::with_theme_choice(items, "catppuccin", None);
        let original = render(SNAPSHOT, Some("p-self"), 160).unwrap();
        for (theme, panel_bg, text_fg, selection_bg) in [
            (
                "catppuccin",
                "\x1b[48;2;24;24;37m",
                "\x1b[38;2;205;214;244m",
                "\x1b[48;5;236m",
            ),
            (
                "catppuccin-latte",
                "\x1b[48;2;239;241;245m",
                "\x1b[38;2;76;79;105m",
                "\x1b[48;2;189;208;245m",
            ),
            ("terminal", "", "", "\x1b[49;7m"),
        ] {
            let width = 160;
            state.set_auto_choice(theme, None);
            let frame = state.terminal_frame(width, 20);
            let details: Vec<_> = frame
                .lines()
                .filter(|line| line.contains("Branch:"))
                .collect();
            assert_eq!(details.len(), usize::from(branch.is_some()), "{frame}");
            if let Some(branch) = branch {
                let text = format!("Branch: {branch}");
                // This ASCII fixture leaves two margin cells on each side and
                // a four-cell indent inside the selection background.
                let padding = " ".repeat(width - 8 - text.len());
                let clear = if panel_bg.is_empty() { "" } else { "\x1b[K" };
                assert_eq!(
                    details[0],
                    format!(
                        "{panel_bg}{text_fg}  {selection_bg}    \x1b[3m{text}\x1b[23m{padding}\x1b[0m{panel_bg}{clear}"
                    ),
                    "{theme}"
                );
            }
            assert!(!frame.contains("Metadata Repo"));
        }
        state.set_auto_choice("catppuccin", None);
        let non_detail_lines = |state: &Ui| {
            state
                .layout(160, 20, true)
                .into_iter()
                .filter(|line| !line.trim().is_empty() && !line.contains("Branch:"))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            non_detail_lines(&state),
            non_detail_lines(&Ui::with_theme_choice(
                rows(SNAPSHOT, Some("p-self"), 160).unwrap(),
                "catppuccin",
                None,
            ))
        );
        assert!(!original.contains("Metadata Repo"));
        for query in ["Metadata Repo", "metadata branch", "never-infer"] {
            state.query = query.into();
            assert!(state.visible().is_empty());
        }
    }
    assert_eq!(std::fs::read_to_string(&log).unwrap().lines().count(), 16);
    std::fs::remove_file(fake).unwrap();
    std::fs::remove_file(log).unwrap();
}

#[test]
fn optional_agent_title_requires_explicit_consistent_uniquely_associated_titles() {
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    snapshot["result"]["snapshot"]["agents"][0]["title"] = Value::from("Metadata-only task");
    let mut state = Ui::with_theme_choice(
        rows(&snapshot.to_string(), Some("p-self"), 160).unwrap(),
        "catppuccin",
        None,
    );
    assert_eq!(
        state.terminal_frame(160, 20),
        Ui::with_theme_choice(
            rows(SNAPSHOT, Some("p-self"), 160).unwrap(),
            "catppuccin",
            None
        )
        .terminal_frame(160, 20)
    );
    state.query = "Metadata-only task".into();
    assert!(state.visible().is_empty());
    for (agent_title, pane_title, expected) in [
        (Value::Null, Value::Null, None),
        (Value::from("Task\nname"), Value::Null, Some("Task name")),
        (Value::Null, Value::from("Task"), Some("Task")),
        (Value::from("Task"), Value::from("Task"), Some("Task")),
        (Value::from("Task"), Value::from("Other"), None),
        (Value::from(" \n"), Value::from(""), None),
        (Value::from(42), Value::Null, None),
    ] {
        snapshot["result"]["snapshot"]["agents"][0]["title"] = agent_title;
        snapshot["result"]["snapshot"]["panes"][2]["title"] = pane_title;
        let items = rows(&snapshot.to_string(), Some("p-self"), 160).unwrap();
        let row = items.iter().find(|r| r.id == "p-b").unwrap();
        assert_eq!(row.agent_metadata.title.as_deref(), expected);
        assert!(items
            .iter()
            .find(|r| r.id == "p-untitled")
            .unwrap()
            .agent_metadata
            .title
            .is_none());
    }
    snapshot["result"]["snapshot"]["agents"][0]["title"] = Value::from("Task");
    snapshot["result"]["snapshot"]["agents"][0]["workspace_id"] = Value::from("wrong");
    assert!(rows(&snapshot.to_string(), None, 160)
        .unwrap()
        .iter()
        .find(|r| r.id == "p-b")
        .unwrap()
        .agent_metadata
        .title
        .is_none());
    snapshot["result"]["snapshot"]["agents"][0]["workspace_id"] = Value::from("w1");
    let duplicate = snapshot["result"]["snapshot"]["agents"][0].clone();
    snapshot["result"]["snapshot"]["agents"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    assert!(rows(&snapshot.to_string(), None, 160)
        .unwrap()
        .iter()
        .find(|r| r.id == "p-b")
        .unwrap()
        .agent_metadata
        .title
        .is_none());
}

#[cfg(unix)]
#[test]
fn contradictory_repository_identity_and_branch_are_not_first_match_wins() {
    use std::os::unix::fs::PermissionsExt;
    let fake = std::path::Path::new("/tmp/opencode").join(format!(
        "crossroads-metadata-conflict-{}",
        std::process::id()
    ));
    for (other_key, other_branch, expected_repository, expected_branch) in [
        ("key", "main", Some(("key", "Repo")), Some("main")),
        ("other-key", "main", None, Some("main")),
        ("key", "other", Some(("key", "Repo")), None),
    ] {
        let response = |key: &str, branch: &str| serde_json::json!({"result":{"type":"worktree_list","source":{"repo_key":key,"repo_name":"Repo"},"worktrees":[{"open_workspace_id":"w1","branch":branch}]}});
        std::fs::write(&fake, format!("#!/bin/sh\nif [ \"$4\" = w1 ]; then printf '%s\\n' '{}'; else printf '%s\\n' '{}'; fi\n", response("key", "main"), response(other_key, other_branch))).unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
        snapshot["result"]["snapshot"]["workspaces"][1]["worktree"] =
            serde_json::json!({"repo_key":"key","repo_name":"Repo"});
        let mut items = rows(&snapshot.to_string(), None, 160).unwrap();
        annotate_worktrees(&mut items, fake.as_os_str(), false);
        let metadata = &items.iter().find(|r| r.id == "p-b").unwrap().agent_metadata;
        assert_eq!(
            metadata
                .repository
                .as_ref()
                .map(|(key, name)| (key.as_str(), name.as_str())),
            expected_repository
        );
        assert_eq!(metadata.branch.as_deref(), expected_branch);
    }
    std::fs::remove_file(fake).unwrap();
}

#[cfg(unix)]
#[test]
fn panes_branch_requires_all_known_repository_keys_to_agree() {
    use crate::selection::TableView;
    use std::os::unix::fs::PermissionsExt;

    let fake = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-panes-branch-{}", std::process::id()));
    let response = |key: Option<&str>| {
        serde_json::json!({"result":{"type":"worktree_list",
        "source":{"repo_key":key},
        "worktrees":[{"open_workspace_id":"w1","branch":"feature/panes"}]}})
    };

    for (snapshot_key, first_key, second_key, show_branch) in [
        (None, Some("worktree-key"), None, true),
        (Some("worktree-key"), Some("worktree-key"), None, true),
        (Some("snapshot-key"), Some("worktree-key"), None, false),
        (None, None, None, true),
        (None, Some("worktree-key"), Some("worktree-key"), true),
        (None, Some("worktree-key"), Some("other-key"), false),
    ] {
        std::fs::write(
            &fake,
            format!(
                "#!/bin/sh\nif [ \"$4\" = w1 ]; then printf '%s\\n' '{}'; else printf '%s\\n' '{}'; fi\n",
                response(first_key),
                response(second_key)
            ),
        )
        .unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
        snapshot["result"]["snapshot"]["workspaces"][1]["worktree"] =
            serde_json::json!({"repo_key":snapshot_key});
        let mut items = rows(&snapshot.to_string(), Some("p-self"), 160).unwrap();
        annotate_worktrees(&mut items, fake.as_os_str(), false);
        let mut state = Ui::with_theme_choice(items, "catppuccin", None);
        state.selected = Some("p-b".into());
        let panes = state.frame_width(160);
        assert_eq!(
            panes.contains("Branch: feature/panes"),
            show_branch,
            "snapshot: {snapshot_key:?}, lookups: {first_key:?}, {second_key:?}\n{panes}"
        );
        state.set_table_view(TableView::Agent);
        assert!(state.frame_width(160).contains("Branch: feature/panes"));
    }
    std::fs::remove_file(fake).unwrap();
}

#[cfg(unix)]
#[test]
fn incomplete_repository_candidates_still_detect_key_conflicts_in_both_directions() {
    use std::os::unix::fs::PermissionsExt;
    let fake = std::path::Path::new("/tmp/opencode").join(format!(
        "crossroads-incomplete-repository-{}",
        std::process::id()
    ));
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    for (snapshot_key, source_key, expected_key) in [
        ("A", "B", None),
        ("A", "A", Some("A")),
        ("A", "", Some("A")),
        ("A", " \t", Some("A")),
    ] {
        for incomplete_name in [Value::from(""), Value::from(" \n"), Value::Null] {
            for incomplete_snapshot in [false, true] {
                let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
                let mut worktree = serde_json::json!({"repo_key":snapshot_key,"repo_name":"Repo"});
                let mut source = serde_json::json!({"repo_key":source_key,"repo_name":"Repo"});
                if incomplete_snapshot {
                    worktree["repo_name"] = incomplete_name.clone();
                } else {
                    source["repo_name"] = incomplete_name.clone();
                }
                snapshot["result"]["snapshot"]["workspaces"][1]["worktree"] = worktree;
                let response = serde_json::json!({"result":{"type":"worktree_list","source":source,"worktrees":[{"open_workspace_id":"w1","branch":"main"}]}});
                std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' '{}'\n", response))
                    .unwrap();
                std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
                let mut items = rows(&snapshot.to_string(), None, 160).unwrap();
                annotate_worktrees(&mut items, fake.as_os_str(), false);
                let metadata = &mut items
                    .iter_mut()
                    .find(|r| r.id == "p-b")
                    .unwrap()
                    .agent_metadata;
                actual.push(metadata.repository.take());
                expected.push(expected_key.and_then(|key| {
                    (!incomplete_snapshot || source_key == key)
                        .then(|| (key.to_owned(), "Repo".to_owned()))
                }));
                assert_eq!(metadata.branch.as_deref(), Some("main"));
            }
        }
    }
    std::fs::remove_file(fake).unwrap();
    assert_eq!(actual, expected);
}

#[test]
fn agent_membership_uses_existing_detection_and_excludes_own_pane() {
    use crate::selection::TableView;
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    let data = &mut snapshot["result"]["snapshot"];
    data["panes"][3]["display_agent"] = Value::from("Pane fallback");
    data["agents"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"pane_id":"p-untitled","name":"Named agent"}));
    let mut state = Ui::with_theme_choice(
        rows(&snapshot.to_string(), Some("p-b"), 160).unwrap(),
        "catppuccin",
        None,
    );
    state.set_table_view(TableView::Agent);
    assert_eq!(
        state
            .visible()
            .iter()
            .map(|&i| state.rows[i].id.as_str())
            .collect::<Vec<_>>(),
        ["p-a", "p-untitled", "p-other"]
    );
    state.query = "PNFLLBCK".into();
    assert_eq!(state.visible().len(), 1);
    assert_eq!(state.rows[state.visible()[0]].id, "p-a");
}

#[cfg(unix)]
#[test]
fn linked_workspace_follows_source_without_reordering_other_blocks_or_panes() {
    use std::os::unix::fs::PermissionsExt;
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    let data = &mut snapshot["result"]["snapshot"];
    data["workspaces"][0]["number"] = Value::from(3);
    data["workspaces"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"workspace_id":"w3","number":2,"label":"Third"}));
    data["tabs"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"tab_id":"t4","workspace_id":"w3","number":1,"label":"Other"}));
    data["panes"].as_array_mut().unwrap().push(serde_json::json!({"pane_id":"p-third","workspace_id":"w3","tab_id":"t4","label":"third pane"}));
    let fake = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-order-{}", std::process::id()));
    let response = serde_json::json!({"result":{"type":"worktree_list","source":{"source_workspace_id":"w1"},"worktrees":[{"open_workspace_id":"w2","is_linked_worktree":true,"branch":"feature/demo"}]}});
    std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' '{}'\n", response)).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    for (source, expected) in [
        (
            "w1",
            [
                "p-b",
                "p-a",
                "p-second-tab",
                "p-other",
                "p-other-untitled",
                "p-third",
            ],
        ),
        (
            "absent",
            [
                "p-b",
                "p-a",
                "p-second-tab",
                "p-third",
                "p-other",
                "p-other-untitled",
            ],
        ),
    ] {
        let mut response = response.clone();
        response["result"]["source"]["source_workspace_id"] = Value::from(source);
        std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' '{}'\n", response)).unwrap();
        let mut items = rows(&snapshot.to_string(), Some("p-self"), 120).unwrap();
        annotate_worktrees(&mut items, fake.as_os_str(), false);
        assert_eq!(
            items
                .iter()
                .find(|r| r.workspace_id == "w2")
                .unwrap()
                .workspace,
            "↳ Same (feature/demo)"
        );
        assert_eq!(
            items
                .iter()
                .filter(|r| expected.contains(&r.id.as_str()))
                .map(|r| r.id.as_str())
                .collect::<Vec<_>>(),
            expected,
            "source {source}"
        );
        let mut state = Ui::with_theme_choice(items, "catppuccin", None);
        let frame = state.terminal_frame(120, 20);
        assert!(frame.contains("↳ Same (feature/demo)"), "{frame}");
        assert!(!frame.contains("w1") && !frame.contains("w2"), "{frame}");
        state.selected = Some("p-second-tab".into());
        state.key(Key::Right);
        assert_eq!(state.selected.as_deref(), Some(expected[3]));
        state.query = "Third".into();
        assert_eq!(state.key(Key::Enter).as_deref(), Some("p-third"));
    }
    std::fs::remove_file(fake).unwrap();
}

#[test]
fn sorts_context_but_preserves_pane_order_without_visible_ids() {
    let output = render(SNAPSHOT, Some("p-self"), 100).unwrap();
    let lines: Vec<_> = output.lines().collect();
    assert_eq!(lines[3], format!("  {}", "─".repeat(96)), "{output}");
    assert!(output.contains("Same") && output.contains("Second"));
    assert!(lines
        .iter()
        .any(|line| line.contains("Claude") && line.contains("working")));
    for (first, second) in [
        ("Claude", "pane 3"),
        ("pane 3", "pane 4"),
        ("pane 4", "Second"),
        ("Second", "codex"),
    ] {
        assert!(output.find(first) < output.find(second), "{output}");
    }
    assert!(lines
        .iter()
        .any(|line| line.contains("codex") && line.contains("idle")));
    assert_eq!(
        lines.len(),
        13 + super::test_support::ui()
            .hints(crate::keymap::Context::Select, 100, 2, false)
            .len()
    );
    assert!(!output.contains("p-self") && !output.contains("p-b"));
}

#[test]
fn unnamed_pane_does_not_display_terminal_title_path() {
    let output = render(SNAPSHOT, Some("p-self"), 160).unwrap();
    assert!(!output.contains("PROJECT_SECRET_PATH_MARKER"), "{output}");
    assert!(!output.contains("/private/example"), "{output}");
    assert!(
        output.lines().any(|line| line.contains("pane 3")),
        "{output}"
    );
    assert!(output.lines().any(|line| line.contains("Same")), "{output}");
}

#[test]
fn explicit_title_then_label_take_precedence_without_using_terminal_title() {
    let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    let pane = &mut snapshot["result"]["snapshot"]["panes"][4];
    assert_eq!(pane["pane_id"], "p-untitled");
    pane["title"] = Value::from("opencode");
    let titled = render(&snapshot.to_string(), Some("p-self"), 160).unwrap();
    assert!(
        titled.lines().any(|line| line.contains("opencode")),
        "{titled}"
    );
    assert!(!titled.contains("PROJECT_SECRET_PATH_MARKER"));

    snapshot["result"]["snapshot"]["panes"][4]["label"] = Value::from("Named pane");
    let labeled = render(&snapshot.to_string(), Some("p-self"), 160).unwrap();
    assert!(
        labeled.lines().any(|line| line.contains("Named pane")),
        "{labeled}"
    );
    assert!(!labeled.contains("PROJECT_SECRET_PATH_MARKER"));
    assert!(!labeled.contains("opencode"));
}

#[test]
fn unnamed_pane_numbers_count_named_visible_rows_and_reset_per_tab() {
    let output = render(SNAPSHOT, Some("p-self"), 160).unwrap();
    let lines: Vec<_> = output.lines().collect();
    assert!(
        lines
            .iter()
            .any(|line| line.contains("Claude") && line.contains("working")),
        "{output}"
    );
    for name in ["pane 3", "pane 4", "pane 1", "pane 2"] {
        assert!(lines.iter().any(|line| line.contains(name)), "{output}");
    }
    assert!(!output.contains("PROJECT_SECRET_PATH_MARKER"));
    assert!(!output.contains("p-self"));

    let without_named_pane = render(SNAPSHOT, Some("p-a"), 160).unwrap();
    assert!(!without_named_pane.contains("p-a"));
    assert!(without_named_pane
        .lines()
        .any(|line| line.contains("pane 2")));
    assert!(without_named_pane
        .lines()
        .any(|line| line.contains("pane 3")));
}

#[test]
fn narrow_width_clips_names_without_rendering_ids_or_unused_status() {
    let output = render(SNAPSHOT, Some("p-self"), 40).unwrap();
    for line in output.lines().skip(1).take(3) {
        assert!(line.chars().count() <= 40, "{line}");
    }
    assert!(output.lines().any(|line| line.contains("Claude")));
    assert!(output.lines().any(|line| line.contains("codex")));
    let long = SNAPSHOT.replace(
        "\"Claude\"",
        "\"An exceedingly verbose agent display name\"",
    );
    assert!(render(&long, Some("p-self"), 40).unwrap().contains('…'));
    assert!(!output.contains("p-b") && !output.lines().nth(2).unwrap().contains("Status"));
}

#[test]
fn narrow_width_also_clips_long_agent_names() {
    let long_agent = SNAPSHOT.replace(
        "\"Claude\"",
        "\"An exceedingly verbose agent display name\"",
    );
    let output = render(&long_agent, Some("p-self"), 40).unwrap();
    assert!(
        output
            .lines()
            .skip(1)
            .take(3)
            .all(|line| line.chars().count() <= 40),
        "{output}"
    );
    assert!(output.contains("An"));
    assert!(output
        .lines()
        .any(|line| line.contains("An") && line.contains('…')));
}

#[test]
fn absent_own_pane_id_and_empty_topology() {
    assert!(render(SNAPSHOT, None, 100).unwrap().contains("popup"));
    let empty = r#"{"id":"test","result":{"type":"session_snapshot","snapshot":{"workspaces":[],"tabs":[],"panes":[],"agents":[],"layouts":[]}}}"#;
    let empty_output = render(empty, None, 40).unwrap();
    assert!(
        empty_output.contains("No matching panes") && empty_output.contains("Agent/Pane"),
        "{empty_output}"
    );
    let lines: Vec<_> = empty_output.lines().collect();
    assert_eq!(lines[3], format!("  {}", "─".repeat(36)), "{empty_output}");
    assert_eq!(lines[4], "            No matching panes", "{empty_output}");
    assert_eq!(
        lines[5], "       r: reset search · a: agents",
        "{empty_output}"
    );
    assert_eq!(lines[6], lines[3], "{empty_output}");
    let footer = empty_output
        .lines()
        .skip(7)
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("/ ", "/");
    assert_eq!(footer.replace(" · ", " "), "j/↓: ↓pane k/↑: ↑pane h/←: ↑tab l/→: ↓tab Tab: ↓ws Shift+Tab: ↑ws Enter: focus Esc: exit ?: keys a: agents", "{empty_output}");
}

#[test]
fn rejects_invalid_response_instead_of_displaying_partial_topology() {
    assert!(render(&SNAPSHOT.replace("session_snapshot", "snapshot"), None, 80).is_err());
    for bad in [
        "not json",
        r#"{"result":{"type":"error"}}"#,
        r#"{"result":{"type":"session_snapshot","snapshot":{"workspaces":[],"tabs":[],"panes":[]}}}"#,
    ] {
        assert!(render(bad, None, 80).is_err(), "{bad}");
    }
}

#[test]
fn sanitizes_terminal_control_characters_in_labels() {
    let unsafe_name = SNAPSHOT.replace("\"Same\"", "\"\\u001b[31mSame\"");
    let output = render(&unsafe_name, Some("p-self"), 100).unwrap();
    assert!(!output.contains('\u{1b}'));
}

#[cfg(unix)]
#[test]
fn linked_workspace_filter_preserves_annotation_order_and_remembered_selection() {
    use std::os::unix::fs::PermissionsExt;
    let fake = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-linked-filter-{}", std::process::id()));
    let response = serde_json::json!({"result":{"type":"worktree_list","source":{"source_workspace_id":"w1"},"worktrees":[{"open_workspace_id":"w2","is_linked_worktree":true,"branch":"feature/demo"}]}});
    std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' '{}'\n", response)).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut items = rows(SNAPSHOT, Some("p-self"), 160).unwrap();
    annotate_worktrees(&mut items, fake.as_os_str(), false);
    std::fs::remove_file(fake).unwrap();
    let mut state = Ui::with_theme_choice(items, "catppuccin", None);
    let whole_order = [
        "p-b",
        "p-a",
        "p-untitled",
        "p-untitled-2",
        "p-second-tab",
        "p-other",
        "p-other-untitled",
    ];
    let linked_order = ["p-other", "p-other-untitled"];
    for (query, expected) in [
        ("", whole_order.as_slice()),
        ("↳ Same", linked_order.as_slice()),
        ("feature/demo", linked_order.as_slice()),
        ("FTR/DM", linked_order.as_slice()),
        ("no-such-workspace", [].as_slice()),
    ] {
        state.query = query.into();
        assert_eq!(
            state
                .visible()
                .iter()
                .map(|&i| state.rows[i].id.as_str())
                .collect::<Vec<_>>(),
            expected,
            "query {query:?}"
        );
    }

    state.selected = Some("p-a".into());
    state.query = "feature/demo".into();
    assert_eq!(
        state.selected_index(&state.visible()),
        state.visible().first().copied()
    );
    let frame = state.layout(160, 20, true).join("\n");
    let plain = state.layout(160, 20, false).join("\n");
    let linked_line = frame
        .lines()
        .find(|line| selected_prefix(line))
        .unwrap_or_else(|| panic!("{frame:?}"));
    assert!(plain.contains("↳ Same (feature/demo)"), "{frame}");
    assert!(plain.contains("Source: Same"), "{plain}");
    assert!(linked_line.contains("codex"), "{frame}");
    assert_eq!(plain.matches("↳ Same (feature/demo)").count(), 1, "{frame}");
    assert!(
        without_name_accent(linked_line).contains("↳ Same (\x1b[4mfeature/demo"),
        "{frame}"
    );
    assert!(
        !plain.contains("Claude") && !plain.contains("Second"),
        "{frame}"
    );
    assert_eq!(state.selected.as_deref(), Some("p-a"));
    state.key(Key::Char('r'));
    assert!(state.query.is_empty());
    assert_eq!(state.selected.as_deref(), Some("p-a"));
    assert_eq!(
        state.rows[state.selected_index(&state.visible()).unwrap()].id,
        "p-a"
    );

    state.query = "feature/demo".into();
    state.key(Key::Down);
    assert_eq!(state.selected.as_deref(), Some("p-other-untitled"));
    state.key(Key::Char('r'));
    assert_eq!(state.selected.as_deref(), Some("p-other-untitled"));

    state.query = "no-such-workspace".into();
    assert!(state.selected_index(&state.visible()).is_none());
    let empty = state.layout(160, 20, true).join("\n");
    assert!(empty.contains("No matching panes"), "{empty}");
    assert!(!empty.lines().any(selected_prefix), "{empty}");
    assert_eq!(state.key(Key::Enter), None);
    assert!(!state.closed);
    state.key(Key::Char('r'));
    state.query = "feature/demo".into();
    state.selected = Some("p-a".into());
    assert_eq!(state.key(Key::Enter).as_deref(), Some("p-other"));
}

#[cfg(unix)]
#[test]
fn parent_repository_key_mismatch_hides_source_without_changing_child_branch() {
    use std::os::unix::fs::PermissionsExt;

    let fake = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-parent-key-{}", std::process::id()));
    let response = serde_json::json!({"result":{"type":"worktree_list",
        "source":{"source_workspace_id":"w1","repo_key":"A"},
        "worktrees":[{"open_workspace_id":"w2","is_linked_worktree":true,"branch":"feature/demo"}]
    }});
    std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' '{}'\n", response)).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let load = |parent_key| {
        let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
        let workspaces = &mut snapshot["result"]["snapshot"]["workspaces"];
        workspaces[0]["worktree"] = serde_json::json!({"repo_key":"A"});
        workspaces[1]["worktree"] = serde_json::json!({"repo_key":parent_key});
        let mut items = rows(&snapshot.to_string(), Some("p-self"), 160).unwrap();
        annotate_worktrees(&mut items, fake.as_os_str(), false);
        Ui::with_theme_choice(items, "catppuccin", None)
    };
    let mut matching = load("A");
    let mut conflicting = load("B");
    std::fs::remove_file(fake).unwrap();

    for state in [&mut matching, &mut conflicting] {
        state.selected = Some("p-other-untitled".into());
    }
    assert_eq!(matching.frame_width(160), conflicting.frame_width(160));
    for state in [&mut matching, &mut conflicting] {
        state.query = "feature/demo".into();
        let visible = state.visible();
        assert_eq!(
            visible
                .iter()
                .map(|&i| state.rows[i].id.as_str())
                .collect::<Vec<_>>(),
            ["p-other", "p-other-untitled"]
        );
        assert_eq!(state.selected_index(&visible), visible.last().copied());
        assert!(state.frame_width(160).contains("Branch: feature/demo"));
    }
    assert!(matching.frame_width(160).contains("Source: Same"));
    let frame = conflicting.frame_width(160);
    assert!(!frame.contains("Source:"), "{frame}");
    assert_eq!(
        conflicting.key(Key::Enter).as_deref(),
        Some("p-other-untitled")
    );
}

#[cfg(unix)]
#[test]
fn verified_blank_source_labels_render_numbered_headings() {
    use serde_json::json;
    use std::os::unix::fs::PermissionsExt;

    let fake = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-blank-source-{}", std::process::id()));
    let response = json!({"result":{"type":"worktree_list",
        "source":{"source_workspace_id":"w1","repo_key":"demo"},
        "worktrees":[{"open_workspace_id":"w2","is_linked_worktree":true,"branch":"feature/demo"}]
    }});
    std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' '{response}'\n")).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut cases = Vec::new();
    for label in ["", " \u{00a0} "] {
        let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
        let workspaces = &mut snapshot["result"]["snapshot"]["workspaces"];
        workspaces[1]["label"] = json!(label);
        workspaces[1]["worktree"] = json!({"repo_key":"demo"});
        let mut items = rows(&snapshot.to_string(), Some("p-self"), 160).unwrap();
        annotate_worktrees(&mut items, fake.as_os_str(), false);
        cases.push(Ui::new(items));
    }
    std::fs::remove_file(fake).unwrap();

    for mut ui in cases {
        assert!(!ui.frame_width(160).contains("Source:"));
        ui.query = "feature/demo".into();
        assert_eq!(
            ui.visible()
                .iter()
                .map(|&i| ui.rows[i].id.as_str())
                .collect::<Vec<_>>(),
            ["p-other", "p-other-untitled"]
        );
        let frame = ui.frame_width(160);
        assert!(frame.contains("Source: [#1]"), "{frame}");
        ui.query = "[#1]".into();
        assert!(ui.visible().is_empty());
    }
}

#[cfg(unix)]
#[test]
fn explicit_response_source_keys_affect_headings_but_not_branch_without_matching_entries() {
    use crate::selection::TableView;
    use serde_json::json;
    use std::os::unix::fs::PermissionsExt;

    let fake = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-response-source-{}", std::process::id()));
    let response = |source, key, worktrees| {
        json!({"result":{"type":"worktree_list",
            "source":{"source_workspace_id":source,"repo_key":key,"repo_name":"Demo repository"},
            "worktrees":worktrees
        }})
    };
    let child = response(
        "w1",
        "A",
        json!([{"open_workspace_id":"w2","is_linked_worktree":true,"branch":"feature/demo"}]),
    );
    let load = |extra: Value, child_first| {
        std::fs::write(
            &fake,
            format!(
                "#!/bin/sh\ncase \"$4\" in\nw1) echo '{extra}' ;;\nw2) echo '{child}' ;;\nesac\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
        if child_first {
            snapshot["result"]["snapshot"]["workspaces"][0]["number"] = json!(0);
        }
        let mut items = rows(&snapshot.to_string(), Some("p-self"), 160).unwrap();
        annotate_worktrees(&mut items, fake.as_os_str(), false);
        std::fs::remove_file(&fake).unwrap();
        let mut state = Ui::with_theme_choice(items, "catppuccin", None);
        state.selected = Some("p-other".into());
        state
    };

    for child_first in [false, true] {
        let mut baseline = load(Value::Null, child_first);
        let unfiltered = baseline.frame_width(160);
        baseline.query = "feature/demo".into();
        let filtered = baseline.frame_width(160);
        assert!(filtered.contains("Source: Same"), "{filtered}");
        assert!(filtered.contains("Branch: feature/demo"), "{filtered}");
        baseline.set_table_view(TableView::Agent);
        baseline.query = "Demo repository".into();
        let agents = baseline.frame_width(160);
        assert!(agents.contains("Demo repository"), "{agents}");
        assert!(agents.contains("feature/demo"), "{agents}");

        for (source, key, entries, heading) in [
            ("w1", "A", json!([]), true),
            ("w2", "B", json!([]), true),
            ("w1", "B", json!([]), false),
            (
                "w2",
                "B",
                json!([{"open_workspace_id":"not-in-snapshot","branch":"other"}]),
                true,
            ),
            (
                "w2",
                "B",
                json!([{"open_workspace_id":"w1"},{"open_workspace_id":"w1"}]),
                false,
            ),
            (
                "w2",
                "B",
                json!([{"open_workspace_id":"w1","is_prunable":true}]),
                false,
            ),
        ] {
            let mut state = load(response(source, key, entries), child_first);
            let case = format!(
                "child response first: {child_first}; response names {source} with key {key}"
            );
            let frame = state.frame_width(160);
            assert!(frame.contains("Branch: feature/demo"), "{case}\n{frame}");
            assert_eq!(frame, unfiltered, "{case}");
            assert_eq!(state.rows.len(), baseline.rows.len());
            assert!(state
                .rows
                .iter()
                .zip(&baseline.rows)
                .all(|(actual, expected)| actual.id == expected.id
                    && actual.agent_metadata == expected.agent_metadata));
            state.query = "feature/demo".into();
            assert_eq!(state.selected.as_deref(), Some("p-other"));
            assert_eq!(
                state.selected_index(&state.visible()),
                state.visible().first().copied()
            );
            let frame = state.frame_width(160);
            assert!(frame.contains("Branch: feature/demo"), "{frame}");
            assert_eq!(frame.contains("Source: Same"), heading, "{case}\n{frame}");
            state.set_table_view(TableView::Agent);
            state.query = "Demo repository".into();
            assert_eq!(state.frame_width(160), agents);
        }
    }
}

#[cfg(unix)]
#[test]
fn filtered_linked_workspaces_keep_verified_source_context_across_interruptions() {
    use crate::input::{Mouse, MouseButton};
    use crate::selection::Hit;
    use serde_json::json;
    use std::os::unix::fs::PermissionsExt;

    let fixtures = [
        ("north", "North project"),
        ("north-a", "TICKET-42"),
        ("north-b", "TICKET-42"),
        ("south", "South project"),
        ("south-a", "TICKET-42"),
        ("orphan", "TICKET-42"),
        ("conflict", "TICKET-42"),
        ("duplicate", "Duplicate project"),
        ("duplicate-a", "TICKET-42"),
        ("wrong-repo", "TICKET-42"),
        ("north-c", "TICKET-42"),
    ];
    let mut workspaces: Vec<_> = fixtures
        .iter()
        .enumerate()
        .map(|(i, (id, label))| json!({"workspace_id": id, "number": i, "label": label}))
        .collect();
    workspaces
        .iter_mut()
        .find(|workspace| workspace["workspace_id"] == "wrong-repo")
        .unwrap()["worktree"] = json!({"repo_key":"different-key"});
    workspaces.push(workspaces[7].clone());
    let snapshot = json!({"result":{"type":"session_snapshot","snapshot":{
        "workspaces": workspaces,
        "tabs": fixtures.iter().map(|(id, _)| json!({"workspace_id": id, "tab_id": "tab", "number": 1, "label": "Shell"})).collect::<Vec<_>>(),
        "panes": fixtures.iter().map(|(id, _)| json!({"workspace_id": id, "tab_id": "tab", "pane_id": id, "label": format!("Pane {id}")})).collect::<Vec<_>>(),
        "agents": [],
    }}});
    let response = |source, children: &[&str]| {
        json!({"result":{"type":"worktree_list","source":{"source_workspace_id":source,"repo_key":"lookup-key"},
            "worktrees": children.iter().map(|id| json!({"open_workspace_id": id, "is_linked_worktree": true, "branch":"feature/ticket"})).collect::<Vec<_>>()}})
    };
    let fake = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-source-groups-{}", std::process::id()));
    std::fs::write(
        &fake,
        format!(
            "#!/bin/sh\ncase \"$4\" in\nnorth) echo '{}' ;;\nsouth) echo '{}' ;;\norphan) echo '{}' ;;\nduplicate) echo '{}' ;;\nesac\n",
            response(
                "north",
                &["north-a", "north-b", "conflict", "north-c", "wrong-repo"]
            ),
            response("south", &["south-a", "conflict"]),
            response("absent", &["orphan"]),
            response("duplicate", &["duplicate-a"]),
        ),
    )
    .unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut items = rows(&snapshot.to_string(), None, 80).unwrap();
    annotate_worktrees(&mut items, fake.as_os_str(), false);
    std::fs::remove_file(fake).unwrap();

    let mut state = Ui::with_theme_choice(items, "catppuccin", None);
    state.popup_size = Some((80, 24));
    state.query = "TICKET-42".into();
    let visible: Vec<_> = state
        .visible()
        .iter()
        .map(|i| state.rows[*i].id.as_str())
        .collect();
    assert_eq!(
        visible,
        [
            "north-a",
            "north-b",
            "conflict",
            "wrong-repo",
            "north-c",
            "south-a",
            "orphan",
            "duplicate-a"
        ]
    );
    let frame = state.layout(80, 24, true);
    let pane_y = |frame: &[String], pane: &str| {
        frame
            .iter()
            .position(|line| line.contains(&format!("Pane {pane}")))
            .unwrap_or_else(|| panic!("{pane}: {frame:?}"))
    };
    let north_b = pane_y(&frame, "north-b");
    let conflict = pane_y(&frame, "conflict");
    let north_c = pane_y(&frame, "north-c");
    assert_eq!(
        frame[north_b - 1],
        format!("      \x1b[2m{}\x1b[22m", "┄".repeat(72))
    );
    for pane in [
        conflict,
        pane_y(&frame, "wrong-repo"),
        pane_y(&frame, "orphan"),
        pane_y(&frame, "duplicate-a"),
    ] {
        assert_eq!(
            frame[pane - 1],
            format!("  \x1b[2m{}\x1b[22m", "┄".repeat(76)),
            "{frame:?}"
        );
    }
    assert!(
        frame[north_c - 1].contains("Source: North project"),
        "{frame:?}"
    );
    let headings: Vec<_> = frame
        .iter()
        .enumerate()
        .filter(|(_, line)| line.contains("Source:"))
        .collect();
    assert_eq!(headings.len(), 3, "{frame:?}");
    assert!(
        headings[0].1.contains("North project")
            && headings[1].1.contains("North project")
            && headings[2].1.contains("South project"),
        "{frame:?}"
    );
    for (y, _) in headings {
        assert_eq!(
            state.key(Key::Mouse(Mouse {
                button: MouseButton::Left,
                x: 5,
                y
            })),
            None
        );
        assert!(!state.closed);
    }
    state.key(Key::Down);
    assert_eq!(state.selected.as_deref(), Some("north-b"));
    state.key(Key::Tab);
    assert_eq!(state.selected.as_deref(), Some("conflict"));
    state.popup_size = Some((80, 16));
    state.follow_selection = false;
    for (start, first, expected_heading) in [(1, "north-b", true), (2, "conflict", false)] {
        state.viewport_start.set(start);
        let frame = state.layout(80, 16, true);
        assert_eq!(state.viewport_start.get(), start, "{frame:?}");
        let y = pane_y(&frame, first);
        assert_eq!(
            frame[y - 1].contains("Source: North project"),
            expected_heading
        );
        assert!(!frame.iter().any(|line| line.contains("Pane north-a")));
        let resumed = pane_y(&frame, "north-c");
        assert!(frame[resumed - 1].contains("Source: North project"));
        let mouse = state.mouse.borrow();
        assert!(!mouse.hits.iter().any(|(_, y, _, _)| *y == resumed - 1));
        assert!(mouse
            .hits
            .iter()
            .any(|(_, y, _, hit)| *y == resumed && *hit == Hit::Pane("north-c".into())));
    }
    state.follow_selection = true;
    for _ in 0..3 {
        state.key(Key::Down);
        let frame = state.layout(80, 16, true);
        assert!(
            frame
                .iter()
                .any(|line| selected_prefix(line) && line.contains("Pane")),
            "{frame:?}"
        );
    }
    state
        .rows
        .iter_mut()
        .find(|row| row.id == "north")
        .unwrap()
        .pane = "TICKET-42 root".into();
    let frame = state.layout(160, 30, false).join("\n");
    assert!(!frame.contains("Source: North project"), "{frame}");
    assert!(frame.contains("Source: South project"), "{frame}");

    state.query.clear();
    let frame = state.layout(80, 30, false);
    assert!(!frame.iter().any(|line| line.contains("Source:")));
    assert_eq!(
        frame[pane_y(&frame, "conflict") - 1],
        format!("      {}", "┄".repeat(72)),
        "{frame:?}"
    );
}
