use std::io::Write;
use std::process::{Command, Stdio};

#[cfg(unix)]
fn fixture_stream(stream: std::os::unix::net::UnixStream) -> std::os::unix::net::UnixStream {
    use std::time::Duration;
    // Accept polling must not leak into fixture I/O on platforms that inherit O_NONBLOCK.
    stream.set_nonblocking(false).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream
}

#[cfg(unix)]
#[test]
fn fixture_stream_waits_for_delayed_data_on_nonblocking_endpoint() {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let (mut client, server) = UnixStream::pair().unwrap();
    server.set_nonblocking(true).unwrap();
    let mut byte = [0];
    assert_eq!(
        (&server).read(&mut byte).unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    let mut server = fixture_stream(server);
    assert_eq!(server.read_timeout().unwrap(), Some(Duration::from_secs(3)));
    assert_eq!(
        server.write_timeout().unwrap(),
        Some(Duration::from_secs(5))
    );
    let writer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        client.write_all(b"q").unwrap();
    });
    server.read_exact(&mut byte).unwrap();
    assert_eq!(&byte, b"q");
    writer.join().unwrap();
}

fn isolated_command(program: &str) -> Command {
    // This path is never populated: all theme resolution stays outside user config.
    let config = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-missing-config-{}", std::process::id()));
    let mut command = Command::new(program);
    command
        .env_remove("HERDR_PLUGIN_CONFIG_DIR")
        .env_remove("HERDR_PLUGIN_CONTEXT_JSON")
        .env_remove("HERDR_SOCKET_PATH")
        .env(
            "HERDR_CONFIG_PATH",
            config.join("missing-herdr-config.toml"),
        )
        .env("XDG_CONFIG_HOME", &config)
        .env("HOME", &config)
        .env_remove("SSH_CONNECTION")
        .env_remove("SSH_CLIENT")
        .env_remove("SSH_TTY");
    command
}

#[cfg(unix)]
#[test]
fn launch_argument_selects_existing_table_and_reconciles_context_before_first_frame() {
    let fake = fake_herdr();
    let log = fake.with_extension("log");
    for (args, context, mode, selected, names) in [
        (
            vec![],
            "p-a",
            "SELECT",
            "Same",
            vec![
                "Claude", "Same", "pane 3", "pane 4", "pane 1", "codex", "pane 2",
            ],
        ),
        (
            vec!["unexpected"],
            "p-a",
            "SELECT",
            "Same",
            vec![
                "Claude", "Same", "pane 3", "pane 4", "pane 1", "codex", "pane 2",
            ],
        ),
        (
            vec!["unexpected", "--setup-keybind"],
            "p-a",
            "SELECT",
            "Same",
            vec![
                "Claude", "Same", "pane 3", "pane 4", "pane 1", "codex", "pane 2",
            ],
        ),
        (
            vec!["--agent"],
            "p-other",
            "AGENT",
            "codex",
            vec!["Claude", "codex"],
        ),
        (
            vec!["--agent"],
            "p-a",
            "AGENT",
            "Claude",
            vec!["Claude", "codex"],
        ),
        (
            vec!["--agent"],
            "missing",
            "AGENT",
            "Claude",
            vec!["Claude", "codex"],
        ),
    ] {
        let output = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
            .args(&args)
            .env("HERDR_BIN_PATH", &fake)
            .env("CROSSROADS_TEST_LOG", &log)
            .env("HERDR_PANE_ID", "p-self")
            .env(
                "HERDR_PLUGIN_CONTEXT_JSON",
                format!(r#"{{"focused_pane_id":"{context}"}}"#),
            )
            .env("COLUMNS", "150")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let text = String::from_utf8_lossy(&output.stdout);
        let badge = if mode == "AGENT" {
            "MODE: AGENTS [all]"
        } else {
            "MODE: PANES"
        };
        assert!(text.contains(badge), "{args:?}: {text}");
        let rows: Vec<_> = text
            .lines()
            .skip(if mode == "AGENT" { 2 } else { 4 })
            .take_while(|line| !line.starts_with("  ─"))
            .filter(|line| !line.starts_with("  ┄"))
            .filter(|line| mode != "AGENT" || line.contains(" | "))
            .collect();
        assert_eq!(rows.len(), names.len(), "{text}");
        for (row, name) in rows.iter().zip(names) {
            assert!(row.contains(name), "{row}");
        }
        assert!(
            rows.iter()
                .find(|row| row.starts_with("  >"))
                .unwrap()
                .contains(selected),
            "{text}"
        );
    }
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        "api snapshot\n".repeat(6)
    );
    std::fs::remove_file(log).unwrap();
    std::fs::remove_file(fake).unwrap();
}

#[cfg(unix)]
#[test]
fn launch_context_initializes_highlight_without_reordering_or_focus() {
    let fake = fake_herdr();
    let log = fake.with_extension("log");
    for (context, expected, input) in [
        (
            Some(r#"{"focused_pane_id":"p-a"}"#),
            "Same",
            b"q".as_slice(),
        ),
        (Some(r#"{"focused_pane_id":"p-other"}"#), "codex", b"q"),
        (Some(r#"{"focused_pane_id":"p-other"}"#), "pane 2", b"jq"),
        (None, "Claude", b"q"),
        (Some(""), "Claude", b"q"),
        (Some("{"), "Claude", b"q"),
        (Some("null"), "Claude", b"q"),
        (Some("[]"), "Claude", b"q"),
        (Some("{}"), "Claude", b"q"),
        (Some(r#"{"focused_pane_id":null}"#), "Claude", b"q"),
        (Some(r#"{"focused_pane_id":42}"#), "Claude", b"q"),
        (Some(r#"{"focused_pane_id":"missing"}"#), "Claude", b"q"),
    ] {
        let mut command = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"));
        command
            .env("HERDR_BIN_PATH", &fake)
            .env("CROSSROADS_TEST_LOG", &log)
            .env_remove("HERDR_PANE_ID")
            .env("COLUMNS", "150")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        if let Some(context) = context {
            command.env("HERDR_PLUGIN_CONTEXT_JSON", context);
        }
        let mut child = command.spawn().unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{context:?}");
        let text = String::from_utf8_lossy(&output.stdout);
        let selected = text.lines().rfind(|line| line.starts_with("  >")).unwrap();
        assert!(selected.contains(expected), "{context:?}: {selected}");
        if expected == "Same" {
            assert!(selected.trim_end().ends_with("Same"), "{selected}");
        }
        assert!(text.find("Claude") < text.find("codex"), "{text}");
    }
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        "api snapshot\n".repeat(12)
    );
    std::fs::remove_file(log).unwrap();
    std::fs::remove_file(fake).unwrap();
}

#[cfg(unix)]
#[test]
fn no_socket_variable_keeps_one_snapshot_and_never_lists_panes_on_retry() {
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, Instant};
    for socket_value in [None, Some("")] {
        let base = std::path::Path::new("/tmp/opencode").join(format!(
            "crossroads-no-env-{}-{}",
            std::process::id(),
            if socket_value.is_some() {
                "empty"
            } else {
                "absent"
            }
        ));
        std::fs::create_dir(&base).unwrap();
        let fake = base.join("herdr");
        let log = base.join("calls");
        std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$CROSSROADS_TEST_LOG\"\nif [ \"$*\" = 'pane list' ]; then exit 9; fi\nif [ \"$*\" = 'api snapshot' ]; then cat '{}'; exit; fi\necho '{{\"result\":{{\"type\":\"worktree_list\",\"worktrees\":[]}}}}'\n", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/topology.json"))).unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut command = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"));
        command
            .env("HERDR_BIN_PATH", &fake)
            .env("CROSSROADS_TEST_LOG", &log)
            .env("HERDR_PANE_ID", "p-self")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        if let Some(value) = socket_value {
            command.env("HERDR_SOCKET_PATH", value);
        } else {
            command.env_remove("HERDR_SOCKET_PATH");
        }
        let mut child = command.spawn().unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        while !log.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(log.exists(), "snapshot did not start");
        // Keep stdin open beyond the 500ms retry interval.
        std::thread::sleep(Duration::from_millis(700));
        child.stdin.take().unwrap().write_all(b"q").unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains("Claude | working"));
        assert_eq!(
            std::fs::read_to_string(&log).unwrap(),
            "api snapshot\nworktree list --workspace w1\nworktree list --workspace w2\n"
        );
        std::fs::remove_dir_all(base).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn live_status_burst_coalesces_frames_and_keeps_quit_responsive() {
    use std::io::{BufRead, BufReader};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;
    use std::time::{Duration, Instant};
    let base = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-burst-{}", std::process::id()));
    std::fs::create_dir(&base).unwrap();
    let listener = UnixListener::bind(base.join("socket")).unwrap();
    listener.set_nonblocking(true).unwrap();
    let fake = base.join("herdr");
    std::fs::write(&fake, format!("#!/bin/sh\nif [ \"$*\" = 'pane list' ]; then echo '{{\"result\":{{\"type\":\"pane_list\",\"panes\":[{{\"pane_id\":\"p-b\"}}]}}}}'; exit; fi\nif [ \"$*\" = 'api snapshot' ]; then cat '{}'; exit; fi\necho '{{\"result\":{{\"type\":\"worktree_list\",\"worktrees\":[]}}}}'\n", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/topology.json"))).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut child = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env("HERDR_BIN_PATH", &fake)
        .env("HERDR_SOCKET_PATH", base.join("socket"))
        .env("HERDR_PANE_ID", "p-self")
        .env("COLUMNS", "65")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break fixture_stream(stream),
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline =>
            {
                std::thread::sleep(Duration::from_millis(10))
            }
            Err(error) => panic!("subscription not opened: {error}"),
        }
    };
    let mut request = String::new();
    BufReader::new(&stream).read_line(&mut request).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&request).unwrap()["method"],
        "events.subscribe"
    );
    stream
        .write_all(
            b"{\"id\":\"crossroads-status\",\"result\":{\"type\":\"subscription_started\"}}\n",
        )
        .unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let stdout = child.stdout.take().unwrap();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if tx.send(line.unwrap()).is_err() {
                break;
            }
        }
    });
    let deadline = Instant::now() + Duration::from_secs(3);
    while !rx
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .unwrap()
        .contains("Claude | working")
    {}
    let mut burst = String::new();
    for index in 0..256 {
        let status = if index == 255 {
            "done"
        } else if index % 2 == 0 {
            "idle"
        } else {
            "blocked"
        };
        burst.push_str(&format!("{{\"event\":\"pane.agent_status_changed\",\"data\":{{\"pane_id\":\"p-b\",\"workspace_id\":\"w1\",\"agent_status\":\"{status}\"}}}}\n"));
    }
    stream.write_all(burst.as_bytes()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut frames = 0;
    let mut got_done = false;
    while let Ok(line) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        if line.contains("Claude | ") {
            frames += 1;
            if line.contains("Claude | done") {
                got_done = true;
                break;
            }
        }
    }
    let started_quit = Instant::now();
    child.stdin.take().unwrap().write_all(b"q").unwrap();
    let quit_deadline = Instant::now() + Duration::from_secs(2);
    while child.try_wait().unwrap().is_none() && Instant::now() < quit_deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let exited = child.try_wait().unwrap().is_some();
    if !exited {
        child.kill().unwrap();
    }
    let output = child.wait_with_output().unwrap();
    reader.join().unwrap();
    std::fs::remove_dir_all(base).unwrap();
    assert!(got_done, "last event not rendered");
    assert!(
        frames <= 16,
        "burst rendered {frames} frames instead of batched redraws"
    );
    assert!(
        exited && output.status.success() && started_quit.elapsed() < Duration::from_secs(2),
        "q blocked behind burst"
    );
}

#[cfg(unix)]
#[test]
fn status_subscription_bootstrap_event_and_later_update_use_exact_pane_id() {
    use std::io::{BufRead, BufReader};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let base = std::path::Path::new("/tmp/opencode").join(format!(
        "crossroads-live-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&base).unwrap();
    let socket = base.join("api.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let fake = base.join("herdr");
    let log = base.join("calls");
    std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$CROSSROADS_TEST_LOG\"\nif [ \"$*\" = 'pane list' ]; then echo '{{\"result\":{{\"type\":\"pane_list\",\"panes\":[{{\"pane_id\":\"p-self\"}},{{\"pane_id\":\"p-a\"}},{{\"pane_id\":\"p-other\"}},{{\"pane_id\":\"p-b\"}}]}}}}'; exit; fi\nif [ \"$*\" = 'api snapshot' ]; then sleep 0.15; cat '{}'; exit; fi\necho '{{\"result\":{{\"type\":\"worktree_list\",\"worktrees\":[]}}}}'\n", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/topology.json"))).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut child = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_TEST_LOG", &log)
        .env("HERDR_SOCKET_PATH", &socket)
        .env("HERDR_PANE_ID", "p-self")
        .env("COLUMNS", "150")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    listener.set_nonblocking(true).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let (mut stream, _) = loop {
        match listener.accept() {
            Ok((stream, address)) => break (fixture_stream(stream), address),
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    && std::time::Instant::now() < deadline =>
            {
                std::thread::sleep(Duration::from_millis(10))
            }
            Err(error) => {
                child.kill().unwrap();
                let _ = child.wait();
                std::fs::remove_dir_all(&base).unwrap();
                panic!("expected status subscription after pane list: {error}");
            }
        }
    };
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line).unwrap();
    let request: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(request["method"], "events.subscribe");
    assert_eq!(
        request["params"]["subscriptions"].as_array().unwrap().len(),
        4
    );
    assert!(request["params"]["subscriptions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s == &serde_json::json!({"type":"pane.agent_status_changed","pane_id":"p-b"})));
    let (tx, rx) = std::sync::mpsc::channel();
    let stdout = child.stdout.take().unwrap();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let mut text = String::new();
    let mut until_status = |status: &str| {
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while let Ok(Ok(line)) =
            rx.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
        {
            let found = line.contains("Claude") && line.contains(status);
            text.push_str(&line);
            text.push('\n');
            if found {
                return true;
            }
        }
        false
    };
    stream
        .write_all(
            format!(
                "{{\"id\":{},\"result\":{{\"type\":\"subscription_started\"}}}}\n",
                request["id"]
            )
            .as_bytes(),
        )
        .unwrap();
    stream.write_all(b"{\"event\":\"pane.agent_status_changed\",\"data\":{\"pane_id\":\"p-b\",\"workspace_id\":\"w1\",\"agent_status\":\"done\"}}\n").unwrap();
    let got_done = until_status("done");
    let got_blocked = if got_done {
        stream.write_all(b"{\"event\":\"pane.agent_status_changed\",\"data\":{\"pane_id\":\"p-other\",\"workspace_id\":\"w1\",\"agent_status\":\"blocked\"}}\n{\"event\":\"pane.agent_status_changed\",\"data\":{\"pane_id\":\"closed-id\",\"workspace_id\":\"w1\",\"agent_status\":\"blocked\"}}\n{\"event\":\"pane.agent_status_changed\",\"data\":{\"pane_id\":\"p-b\",\"workspace_id\":\"w1\",\"agent_status\":\"blocked\"}}\n").unwrap();
        until_status("blocked")
    } else {
        false
    };
    if got_blocked {
        child.stdin.take().unwrap().write_all(b"q").unwrap();
    } else {
        child.kill().unwrap();
    }
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while child.try_wait().unwrap().is_none() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let exited = child.try_wait().unwrap().is_some();
    if !exited {
        child.kill().unwrap();
    }
    let output = child.wait_with_output().unwrap();
    reader.join().unwrap();
    for line in rx.try_iter() {
        text.push_str(&line.unwrap());
        text.push('\n');
    }
    let calls = std::fs::read_to_string(&log).unwrap();
    std::fs::remove_dir_all(base).unwrap();
    assert!(got_done, "done not rendered before deadline: {text}");
    assert!(got_blocked, "blocked not rendered before deadline: {text}");
    assert!(exited && output.status.success(), "{text}");
    assert!(
        text.lines()
            .any(|l| l.contains("Claude") && l.contains("done")),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|l| l.contains("Claude") && l.contains("blocked")),
        "{text}"
    );
    assert!(
        !text
            .lines()
            .any(|l| l.contains("codex") && l.contains("blocked")),
        "{text}"
    );
    assert_eq!(
        calls.lines().take(2).collect::<Vec<_>>(),
        ["pane list", "api snapshot"]
    );
}

#[cfg(unix)]
#[test]
fn disconnected_status_socket_resubscribes_then_resnapshots_before_updates() {
    use std::io::{BufRead, BufReader};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;
    use std::time::{Duration, Instant};
    for buffered_status in [None, Some("idle"), Some("retry")] {
        let base = std::path::Path::new("/tmp/opencode").join(format!(
            "crossroads-resync-{}-{}",
            std::process::id(),
            buffered_status.unwrap_or("snapshot")
        ));
        std::fs::create_dir(&base).unwrap();
        let listener = UnixListener::bind(base.join("socket")).unwrap();
        listener.set_nonblocking(true).unwrap();
        let fake = base.join("herdr");
        let log = base.join("calls");
        let mut replacement: serde_json::Value =
            serde_json::from_str(include_str!("fixtures/topology.json")).unwrap();
        replacement["result"]["snapshot"]["agents"][0]["agent_status"] = "done".into();
        std::fs::write(base.join("replacement.json"), replacement.to_string()).unwrap();
        std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$CROSSROADS_TEST_LOG\"\nif [ \"$*\" = 'pane list' ]; then echo '{{\"result\":{{\"type\":\"pane_list\",\"panes\":[{{\"pane_id\":\"p-b\"}}]}}}}'; exit; fi\nif [ \"$*\" = 'api snapshot' ]; then\n  if [ -f \"$CROSSROADS_BASE/first\" ]; then\n    touch \"$CROSSROADS_BASE/second-started\"\n    while [ ! -f \"$CROSSROADS_BASE/release\" ]; do sleep 0.01; done\n    if [ \"$CROSSROADS_RETRY\" = '1' ] && [ ! -f \"$CROSSROADS_BASE/failed\" ]; then touch \"$CROSSROADS_BASE/failed\"; echo invalid; exit; fi\n    cat \"$CROSSROADS_BASE/replacement.json\"\n  else\n    touch \"$CROSSROADS_BASE/first\"\n    cat '{}'\n  fi\n  exit\nfi\necho '{{\"result\":{{\"type\":\"worktree_list\",\"worktrees\":[]}}}}'\n", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/topology.json"))).unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut child = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
            .env("HERDR_BIN_PATH", &fake)
            .env("CROSSROADS_TEST_LOG", &log)
            .env("CROSSROADS_BASE", &base)
            .env(
                "HERDR_PLUGIN_CONTEXT_JSON",
                r#"{"focused_pane_id":"p-other"}"#,
            )
            .env(
                "CROSSROADS_RETRY",
                if buffered_status == Some("retry") {
                    "1"
                } else {
                    "0"
                },
            )
            .env("HERDR_SOCKET_PATH", base.join("socket"))
            .env("HERDR_PANE_ID", "p-self")
            .env("COLUMNS", "65")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (lines_tx, lines_rx) = std::sync::mpsc::channel();
        let stdout = child.stdout.take().unwrap();
        let reader = std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                if lines_tx.send(line.unwrap()).is_err() {
                    break;
                }
            }
        });
        let mut output_lines = Vec::new();
        let mut until_line = |needle: &str| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                let remaining = deadline.saturating_duration_since(Instant::now());
                let line = lines_rx
                    .recv_timeout(remaining)
                    .expect("expected rendered status before deadline");
                let found = line.contains(needle);
                output_lines.push(line);
                if found {
                    break output_lines.len();
                }
            }
        };
        let accept = |listener: &UnixListener| {
            let deadline = std::time::Instant::now() + Duration::from_secs(3);
            loop {
                match listener.accept() {
                    Ok((stream, _)) => break fixture_stream(stream),
                    Err(error)
                        if error.kind() == std::io::ErrorKind::WouldBlock
                            && std::time::Instant::now() < deadline =>
                    {
                        std::thread::sleep(Duration::from_millis(10))
                    }
                    Err(error) => panic!("subscription not re-established: {error}"),
                }
            }
        };
        let mut first = accept(&listener);
        let mut line = String::new();
        BufReader::new(&first).read_line(&mut line).unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&line).unwrap()["method"],
            "events.subscribe"
        );
        first
            .write_all(
                b"{\"id\":\"crossroads-status\",\"result\":{\"type\":\"subscription_started\"}}\n",
            )
            .unwrap();
        first.write_all(b"{\"event\":\"pane.agent_status_changed\",\"data\":{\"pane_id\":\"p-b\",\"workspace_id\":\"w1\",\"agent_status\":\"blocked\"}}\n").unwrap();
        until_line("Claude | blocked");
        until_line("codex | idle");
        // Force another pre-navigation repaint, independent of bootstrap scheduling.
        first.write_all(b"{\"event\":\"pane.agent_status_changed\",\"data\":{\"pane_id\":\"p-b\",\"workspace_id\":\"w1\",\"agent_status\":\"blocked\"}}\n").unwrap();
        until_line("Claude | blocked");
        let navigation_checkpoint = until_line("codex | idle");
        child.stdin.as_mut().unwrap().write_all(b"j").unwrap();
        until_line("  >");
        let deadline = Instant::now() + Duration::from_secs(3);
        while !base.join("first").exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            base.join("first").exists(),
            "initial snapshot did not start"
        );
        drop(first);
        let mut second = accept(&listener);
        line.clear();
        BufReader::new(&second).read_line(&mut line).unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&line).unwrap()["params"]["subscriptions"][0]
                ["pane_id"],
            "p-b"
        );
        second
            .write_all(
                b"{\"id\":\"crossroads-status\",\"result\":{\"type\":\"subscription_started\"}}\n",
            )
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        while !base.join("second-started").exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        if !base.join("second-started").exists() {
            child.kill().unwrap();
            let _ = child.wait();
            panic!("reconnect snapshot did not start");
        }
        if let Some(status) = buffered_status.filter(|status| *status != "retry") {
            second.write_all(format!("{{\"event\":\"pane.agent_status_changed\",\"data\":{{\"pane_id\":\"p-b\",\"workspace_id\":\"w1\",\"agent_status\":\"{status}\"}}}}\n").as_bytes()).unwrap();
        }
        std::fs::write(base.join("release"), "").unwrap();
        let mut retry_connection = None;
        if buffered_status == Some("retry") {
            let deadline = Instant::now() + Duration::from_secs(3);
            while !base.join("failed").exists() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(10));
            }
            assert!(
                base.join("failed").exists(),
                "first reconnect snapshot did not fail"
            );
            if let Err(error) = second.shutdown(std::net::Shutdown::Both) {
                assert_eq!(error.kind(), std::io::ErrorKind::NotConnected, "{error}");
            }
            let mut third = accept(&listener);
            line.clear();
            BufReader::new(&third).read_line(&mut line).unwrap();
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&line).unwrap()["method"],
                "events.subscribe"
            );
            third.write_all(b"{\"id\":\"crossroads-status\",\"result\":{\"type\":\"subscription_started\"}}\n").unwrap();
            retry_connection = Some(third);
        }
        let mut expected = buffered_status
            .filter(|status| *status != "retry")
            .unwrap_or("done");
        until_line(&format!("Claude | {expected}"));
        if buffered_status == Some("idle") {
            second.write_all(b"{\"event\":\"pane.agent_status_changed\",\"data\":{\"pane_id\":\"p-b\",\"workspace_id\":\"w1\",\"agent_status\":\"done\"}}\n").unwrap();
            until_line("Claude | done");
            expected = "done";
        }
        until_line("  >");
        drop(retry_connection);
        child.stdin.take().unwrap().write_all(b"q").unwrap();
        let output = child.wait_with_output().unwrap();
        reader.join().unwrap();
        assert!(output.status.success());
        output_lines.extend(lines_rx.try_iter());
        let initial_selections: Vec<_> = output_lines[..navigation_checkpoint]
            .iter()
            .filter(|line| line.starts_with("  >"))
            .collect();
        assert!(
            initial_selections.len() >= 2
                && initial_selections.iter().all(|line| line.contains("codex")),
            "{initial_selections:?}"
        );
        let selections: Vec<_> = output_lines[navigation_checkpoint..]
            .iter()
            .filter(|line| line.starts_with("  >"))
            .collect();
        assert!(selections.len() >= 2, "{output_lines:?}");
        assert!(
            selections.iter().all(|line| line.contains("pane 2")),
            "{selections:?}"
        );
        let last_agent = output_lines
            .iter()
            .rfind(|line| line.contains("Claude | "))
            .unwrap();
        assert!(
            last_agent.contains(&format!("Claude | {expected}")),
            "{output_lines:?}"
        );
        assert!(
            output_lines
                .iter()
                .any(|line| line.contains("Claude | blocked")),
            "{output_lines:?}"
        );
        let calls = std::fs::read_to_string(&log).unwrap();
        assert!(calls.starts_with("pane list\napi snapshot\n"), "{calls}");
        let expected_calls = if buffered_status == Some("retry") {
            3
        } else {
            2
        };
        assert_eq!(
            calls.matches("pane list\n").count(),
            expected_calls,
            "{calls}"
        );
        assert_eq!(
            calls.matches("api snapshot\n").count(),
            expected_calls,
            "{calls}"
        );
        std::fs::remove_dir_all(base).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn reconnect_installs_snapshot_while_status_sender_is_still_active() {
    use std::io::{BufRead, BufReader};
    use std::net::Shutdown;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    let base = std::path::Path::new("/tmp/opencode").join(format!(
        "crossroads-active-reconnect-{}",
        std::process::id()
    ));
    std::fs::create_dir(&base).unwrap();
    let listener = UnixListener::bind(base.join("socket")).unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut replacement: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/topology.json")).unwrap();
    replacement["result"]["snapshot"]["workspaces"][1]["label"] = "Fresh topology".into();
    std::fs::write(base.join("replacement.json"), replacement.to_string()).unwrap();
    let fake = base.join("herdr");
    std::fs::write(&fake, format!("#!/bin/sh\nif [ \"$*\" = 'pane list' ]; then echo '{{\"result\":{{\"type\":\"pane_list\",\"panes\":[{{\"pane_id\":\"p-b\"}}]}}}}'; exit; fi\nif [ \"$*\" = 'api snapshot' ]; then\n  if [ -f \"$CROSSROADS_BASE/first\" ]; then\n    touch \"$CROSSROADS_BASE/held\"\n    while [ ! -f \"$CROSSROADS_BASE/release\" ]; do sleep 0.01; done\n    cat \"$CROSSROADS_BASE/replacement.json\"\n  else\n    touch \"$CROSSROADS_BASE/first\"\n    cat '{}'\n  fi\n  exit\nfi\necho '{{\"result\":{{\"type\":\"worktree_list\",\"worktrees\":[]}}}}'\n", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/topology.json"))).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut child = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_BASE", &base)
        .env("HERDR_SOCKET_PATH", base.join("socket"))
        .env("HERDR_PANE_ID", "p-self")
        .env("COLUMNS", "150")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let (tx, rx) = std::sync::mpsc::sync_channel(256);
    let stdout = child.stdout.take().unwrap();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if tx.send(line.unwrap()).is_err() {
                break;
            }
        }
    });
    let accept = || {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            match listener.accept() {
                Ok((stream, _)) => {
                    let mut stream = fixture_stream(stream);
                    let mut request = String::new();
                    BufReader::new(&stream).read_line(&mut request).unwrap();
                    assert_eq!(
                        serde_json::from_str::<serde_json::Value>(&request).unwrap()["method"],
                        "events.subscribe"
                    );
                    stream.write_all(b"{\"id\":\"crossroads-status\",\"result\":{\"type\":\"subscription_started\"}}\n").unwrap();
                    break stream;
                }
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock
                        && Instant::now() < deadline =>
                {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(error) => panic!("subscription not opened: {error}"),
            }
        }
    };
    let first = accept();
    let deadline = Instant::now() + Duration::from_secs(3);
    while !base.join("first").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(base.join("first").exists());
    drop(first);
    let second = accept();
    let deadline = Instant::now() + Duration::from_secs(3);
    while !base.join("held").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(base.join("held").exists());

    let stop = Arc::new(AtomicBool::new(false));
    let sent = Arc::new(AtomicUsize::new(0));
    let sending = stop.clone();
    let count = sent.clone();
    let mut writer_stream = second.try_clone().unwrap();
    let writer = std::thread::spawn(move || {
        let event = b"{\"event\":\"pane.agent_status_changed\",\"data\":{\"pane_id\":\"p-b\",\"workspace_id\":\"w1\",\"agent_status\":\"idle\"}}\n";
        while !sending.load(Ordering::Relaxed) {
            if writer_stream.write_all(event).is_err() {
                break;
            }
            count.fetch_add(1, Ordering::Relaxed);
        }
    });
    let deadline = Instant::now() + Duration::from_secs(3);
    while sent.load(Ordering::Relaxed) < 1100 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let prefilled = sent.load(Ordering::Relaxed);
    std::fs::write(base.join("release"), "").unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut installed = false;
    let mut installed_during_traffic = false;
    while let Ok(line) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        if line.contains("Fresh topology") {
            installed = true;
            installed_during_traffic = !writer.is_finished();
            break;
        }
    }
    // Installation can beat the writer's next scheduling turn in release builds.
    // Keep the stream open and verify actual further traffic within the original
    // deadline, rather than requiring a write in the same instant as installation.
    while installed
        && sent.load(Ordering::Relaxed) <= prefilled
        && !writer.is_finished()
        && Instant::now() < deadline
    {
        std::thread::sleep(Duration::from_millis(1));
    }
    let still_sending = installed_during_traffic
        && sent.load(Ordering::Relaxed) > prefilled
        && !writer.is_finished();
    stop.store(true, Ordering::Relaxed);
    let _ = second.shutdown(Shutdown::Both);
    writer.join().unwrap();
    child.stdin.take().unwrap().write_all(b"q").unwrap();
    let quit_deadline = Instant::now() + Duration::from_secs(3);
    while rx
        .recv_timeout(quit_deadline.saturating_duration_since(Instant::now()))
        .is_ok()
    {}
    if child.try_wait().unwrap().is_none() {
        child.kill().unwrap();
    }
    let output = child.wait_with_output().unwrap();
    reader.join().unwrap();
    std::fs::remove_dir_all(base).unwrap();
    assert!(
        prefilled >= 1100,
        "did not queue more than a batch: {prefilled}"
    );
    assert!(installed && still_sending, "snapshot was not installed during active status traffic: installed={installed}, still_sending={still_sending}");
    assert!(output.status.success());
}

#[cfg(unix)]
#[test]
fn blocked_reconnect_snapshot_does_not_block_quit() {
    use std::io::{BufRead, BufReader};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;
    use std::time::{Duration, Instant};
    struct ReleaseOnDrop(std::path::PathBuf);
    impl Drop for ReleaseOnDrop {
        fn drop(&mut self) {
            let _ = std::fs::write(&self.0, "");
        }
    }
    let base = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-reconnect-quit-{}", std::process::id()));
    std::fs::create_dir(&base).unwrap();
    let release_on_drop = ReleaseOnDrop(base.join("release"));
    let listener = UnixListener::bind(base.join("socket")).unwrap();
    listener.set_nonblocking(true).unwrap();
    let fake = base.join("herdr");
    std::fs::write(&fake, format!("#!/bin/sh\nif [ \"$*\" = 'pane list' ]; then echo '{{\"result\":{{\"type\":\"pane_list\",\"panes\":[{{\"pane_id\":\"p-b\"}}]}}}}'; exit; fi\nif [ \"$*\" = 'api snapshot' ]; then\n  if [ -f \"$CROSSROADS_BASE/first\" ]; then\n    touch \"$CROSSROADS_BASE/held\"\n    while [ ! -f \"$CROSSROADS_BASE/release\" ]; do sleep 0.01; done\n  else touch \"$CROSSROADS_BASE/first\"; fi\n  cat '{}'\n  exit\nfi\necho '{{\"result\":{{\"type\":\"worktree_list\",\"worktrees\":[]}}}}'\n", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/topology.json"))).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut child = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_BASE", &base)
        .env("HERDR_SOCKET_PATH", base.join("socket"))
        .env("HERDR_PANE_ID", "p-self")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let accept = || {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            match listener.accept() {
                Ok((stream, _)) => break fixture_stream(stream),
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock
                        && Instant::now() < deadline =>
                {
                    std::thread::sleep(Duration::from_millis(10))
                }
                Err(error) => panic!("expected subscription: {error}"),
            }
        }
    };
    let mut first = accept();
    let mut request = String::new();
    BufReader::new(&first).read_line(&mut request).unwrap();
    first
        .write_all(
            b"{\"id\":\"crossroads-status\",\"result\":{\"type\":\"subscription_started\"}}\n",
        )
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while !base.join("first").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(base.join("first").exists());
    drop(first);
    let mut second = accept();
    request.clear();
    BufReader::new(&second).read_line(&mut request).unwrap();
    second
        .write_all(
            b"{\"id\":\"crossroads-status\",\"result\":{\"type\":\"subscription_started\"}}\n",
        )
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while !base.join("held").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    // Always unblock the fake CLI before waiting for the child, even when the assertion fails.
    let held = base.join("held").exists();
    child.stdin.as_mut().unwrap().write_all(b"q").unwrap();
    let deadline = Instant::now() + Duration::from_millis(350);
    let mut exited = false;
    while Instant::now() < deadline {
        if child.try_wait().unwrap().is_some() {
            exited = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    std::fs::write(base.join("release"), "").unwrap();
    if !exited {
        child.kill().unwrap();
    }
    let output = child.wait_with_output().unwrap();
    drop(release_on_drop);
    std::fs::remove_dir_all(base).unwrap();
    assert!(held, "reconnect snapshot did not reach the held command");
    assert!(exited, "q was blocked by reconnect snapshot");
    assert!(output.status.success());
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn full_reconnect_listen_queue_does_not_block_quit() {
    use std::io::{BufRead, BufReader};
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::time::{Duration, Instant};

    unsafe extern "C" {
        fn listen(fd: std::ffi::c_int, backlog: std::ffi::c_int) -> std::ffi::c_int;
    }
    let base = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-full-queue-{}", std::process::id()));
    std::fs::create_dir(&base).unwrap();
    let socket = base.join("socket");
    let listener = UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let fake = base.join("herdr");
    let log = base.join("calls");
    std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$CROSSROADS_TEST_LOG\"\nif [ \"$*\" = 'pane list' ]; then echo '{{\"result\":{{\"type\":\"pane_list\",\"panes\":[{{\"pane_id\":\"p-b\"}}]}}}}'; exit; fi\nif [ \"$*\" = 'api snapshot' ]; then cat '{}'; exit; fi\necho '{{\"result\":{{\"type\":\"worktree_list\",\"worktrees\":[]}}}}'\n", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/topology.json"))).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut child = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_TEST_LOG", &log)
        .env("HERDR_SOCKET_PATH", &socket)
        .env("HERDR_PANE_ID", "p-self")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut first = loop {
        match listener.accept() {
            Ok((stream, _)) => break fixture_stream(stream),
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline =>
            {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => {
                child.kill().unwrap();
                let _ = child.wait();
                panic!("initial subscription not opened: {error}");
            }
        }
    };
    let mut request = String::new();
    BufReader::new(&first).read_line(&mut request).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&request).unwrap()["method"],
        "events.subscribe"
    );
    first
        .write_all(
            b"{\"id\":\"crossroads-status\",\"result\":{\"type\":\"subscription_started\"}}\n",
        )
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while !std::fs::read_to_string(&log)
        .unwrap_or_default()
        .contains("api snapshot\n")
        && Instant::now() < deadline
    {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(std::fs::read_to_string(&log)
        .unwrap()
        .contains("api snapshot\n"));
    // Queue one connection before shrinking the backlog to zero; keep it unaccepted.
    let _queued = UnixStream::connect(&socket).unwrap();
    // SAFETY: the listener owns a valid listening socket and remains alive here.
    assert_eq!(unsafe { listen(listener.as_raw_fd(), 0) }, 0);
    drop(first);
    let deadline = Instant::now() + Duration::from_secs(3);
    while std::fs::read_to_string(&log)
        .unwrap()
        .matches("pane list\n")
        .count()
        < 2
        && Instant::now() < deadline
    {
        std::thread::sleep(Duration::from_millis(10));
    }
    let retried = std::fs::read_to_string(&log)
        .unwrap()
        .matches("pane list\n")
        .count()
        >= 2;
    std::thread::sleep(Duration::from_millis(60));
    let no_second_snapshot = std::fs::read_to_string(&log)
        .unwrap()
        .matches("api snapshot\n")
        .count()
        == 1;
    child.stdin.take().unwrap().write_all(b"q").unwrap();
    let deadline = Instant::now() + Duration::from_millis(350);
    while child.try_wait().unwrap().is_none() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let exited = child.try_wait().unwrap().is_some();
    if !exited {
        child.kill().unwrap();
    }
    let output = child.wait_with_output().unwrap();
    std::fs::remove_dir_all(base).unwrap();
    assert!(
        retried && no_second_snapshot,
        "reconnect did not reach a full queue"
    );
    assert!(
        exited && output.status.success(),
        "q waited for full reconnect queue"
    );
}

#[cfg(unix)]
#[test]
fn valid_pane_preflight_without_socket_uses_single_snapshot_and_exits() {
    use std::os::unix::fs::PermissionsExt;
    let base = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-no-socket-{}", std::process::id()));
    std::fs::create_dir(&base).unwrap();
    let fake = base.join("herdr");
    let log = base.join("calls");
    std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$CROSSROADS_TEST_LOG\"\nif [ \"$*\" = 'pane list' ]; then echo '{{\"result\":{{\"type\":\"pane_list\",\"panes\":[{{\"pane_id\":\"p-b\"}}]}}}}'; exit; fi\nif [ \"$*\" = 'api snapshot' ]; then cat '{}'; exit; fi\necho '{{\"result\":{{\"type\":\"worktree_list\",\"worktrees\":[]}}}}'\n", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/topology.json"))).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let output = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_TEST_LOG", &log)
        .env("HERDR_SOCKET_PATH", base.join("missing.sock"))
        .env("HERDR_PANE_ID", "p-self")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Claude | working"));
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        "pane list\napi snapshot\nworktree list --workspace w1\nworktree list --workspace w2\n"
    );
    std::fs::remove_dir_all(base).unwrap();
}

#[cfg(unix)]
fn no_focus_case(input: &[u8]) -> (std::process::Output, Option<serde_json::Value>) {
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::UnixListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let socket = std::path::Path::new("/tmp/opencode").join(format!(
        "crossroads-focus-{}-{}.sock",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let listener = UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let fake = fake_herdr();
    let log = fake.with_extension("log");
    let mut child = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_TEST_LOG", &log)
        .env("HERDR_SOCKET_PATH", &socket)
        .env("HERDR_PANE_ID", "p-self")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let request = loop {
        match listener.accept() {
            Ok((stream, _)) => {
                let mut stream = fixture_stream(stream);
                let mut line = String::new();
                BufReader::new(&stream).read_line(&mut line).unwrap();
                stream
                    .write_all(
                        b"{\"id\":\"crossroads-focus\",\"result\":{\"type\":\"pane_info\",\"pane\":{\"pane_id\":\"p-b\",\"focused\":true}}}\n",
                    )
                    .unwrap();
                break Some(serde_json::from_str(&line).unwrap());
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if child.try_wait().unwrap().is_some() {
                    break None;
                }
                std::thread::yield_now();
            }
            Err(e) => panic!("accept: {e}"),
        }
    };
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        "pane list\napi snapshot\n"
    );
    std::fs::remove_file(log).unwrap();
    std::fs::remove_file(fake).unwrap();
    std::fs::remove_file(socket).unwrap();
    (output, request)
}

#[cfg(unix)]
fn focus_case(input: &[u8], reply: &str) -> (std::process::Output, serde_json::Value) {
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::UnixListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let socket = std::path::Path::new("/tmp/opencode").join(format!(
        "crossroads-select-{}-{}.sock",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let listener = UnixListener::bind(&socket).unwrap();
    let fake = fake_herdr();
    let log = fake.with_extension("log");
    let mut child = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_TEST_LOG", &log)
        .env("HERDR_SOCKET_PATH", &socket)
        .env("HERDR_PANE_ID", "p-self")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    listener.set_nonblocking(true).unwrap();
    let request = loop {
        match listener.accept() {
            Ok((stream, _)) => {
                let mut stream = fixture_stream(stream);
                let mut line = String::new();
                BufReader::new(&stream).read_line(&mut line).unwrap();
                stream.write_all(reply.as_bytes()).unwrap();
                break serde_json::from_str::<serde_json::Value>(&line).unwrap();
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if child.try_wait().unwrap().is_some() {
                    panic!("no focus request");
                }
                std::thread::yield_now();
            }
            Err(e) => panic!("accept: {e}"),
        }
    };
    let deadline = Instant::now() + Duration::from_secs(3);
    let expired = loop {
        if child.try_wait().unwrap().is_some() {
            break false;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            break true;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        "pane list\napi snapshot\n"
    );
    std::fs::remove_file(log).unwrap();
    std::fs::remove_file(fake).unwrap();
    std::fs::remove_file(socket).unwrap();
    assert!(!expired, "focus reply hung until test watchdog killed it");
    (output, request)
}

#[cfg(unix)]
#[test]
fn select_enter_focuses_visible_filtered_fallback_by_id() {
    for ending in ["\n", ""] {
        let reply = format!(
            "{{\"id\":\"crossroads-focus\",\"result\":{{\"type\":\"pane_info\",\"pane\":{{\"pane_id\":\"p-other\",\"focused\":true}}}}}}{ending}"
        );
        let (output, request) = focus_case(b"fcodex\r\r", &reply);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            request,
            serde_json::json!({"id":"crossroads-focus","method":"pane.focus","params":{"pane_id":"p-other"}})
        );
    }
}

#[cfg(unix)]
#[test]
fn stale_or_invalid_focus_response_fails_without_another_target() {
    for reply in [
        "{\"id\":\"crossroads-focus\",\"error\":{\"code\":\"not_found\",\"message\":\"pane not found\"}}\n",
        "{\"id\":\"wrong\",\"result\":{\"type\":\"pane_info\"}}\n",
        "{\"id\":\"crossroads-focus\",\"result\":{}}\n",
        "{\"id\":\"crossroads-focus\",\"result\":{\"type\":\"wrong\",\"pane\":{\"pane_id\":\"p-b\",\"focused\":true}}}\n",
        "{\"id\":\"crossroads-focus\",\"result\":{\"type\":\"pane_info\"}}\n",
        "{\"id\":\"crossroads-focus\",\"result\":{\"type\":\"pane_info\",\"pane\":{\"pane_id\":\"p-other\",\"focused\":true}}}\n",
        "{\"id\":\"crossroads-focus\",\"result\":{\"type\":\"pane_info\",\"pane\":{\"pane_id\":\"p-b\",\"focused\":false}}}\n",
        "broken\n",
    ] {
        let (output, request) = focus_case(b"\r", reply);
        assert!(!output.status.success());
        assert_eq!(request, serde_json::json!({"id":"crossroads-focus","method":"pane.focus","params":{"pane_id":"p-b"}}));
    }
}

#[cfg(unix)]
#[test]
fn overlong_focus_reply_is_rejected() {
    let reply = format!(
        "{{\"id\":\"crossroads-focus\",\"result\":{{\"type\":\"pane_info\",\"pane\":{{\"pane_id\":\"p-b\",\"focused\":true}},\"padding\":\"{}\"}}}}\n",
        "x".repeat(20_000)
    );
    let (output, request) = focus_case(b"\r", &reply);
    assert!(!output.status.success(), "overlong reply was accepted");
    assert_eq!(request["params"]["pane_id"], "p-b");
}

#[cfg(unix)]
#[test]
fn trickling_focus_reply_expires_at_overall_deadline() {
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::UnixListener;
    use std::time::{Duration, Instant};

    let socket = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-trickle-{}.sock", std::process::id()));
    let listener = UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let fake = fake_herdr();
    let log = fake.with_extension("log");
    let mut child = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_TEST_LOG", &log)
        .env("HERDR_SOCKET_PATH", &socket)
        .env("HERDR_PANE_ID", "p-self")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"\r").unwrap();
    let watchdog = Instant::now() + Duration::from_secs(3);
    let mut stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break fixture_stream(stream),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < watchdog => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                child.kill().unwrap();
                let _ = child.wait();
                panic!("no focus request before watchdog: {e}");
            }
        }
    };
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line).unwrap();
    let request: serde_json::Value = serde_json::from_str(&line).unwrap();
    let started = Instant::now();
    // Keep bytes arriving within the overall reply deadline; never send a newline.
    for _ in 0..9 {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if let Err(error) = stream.write_all(b" ") {
            // Darwin may report ENOTCONN instead of EPIPE after the peer closes.
            assert!(
                matches!(
                    error.kind(),
                    std::io::ErrorKind::BrokenPipe | std::io::ErrorKind::NotConnected
                ),
                "unexpected trickle write error: {error}"
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    // Socket closure does not imply completion of the process's error
    // reporting and exit. Wait for exit within the same original 800ms bound.
    let exit_deadline = started + Duration::from_millis(800);
    let finished = loop {
        if child.try_wait().unwrap().is_some() {
            break true;
        }
        if Instant::now() >= exit_deadline {
            break false;
        }
        std::thread::sleep(Duration::from_millis(1));
    };
    let elapsed = started.elapsed();
    if !finished {
        child.kill().unwrap();
    }
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        "pane list\napi snapshot\n"
    );
    std::fs::remove_file(log).unwrap();
    std::fs::remove_file(fake).unwrap();
    std::fs::remove_file(socket).unwrap();
    assert!(
        finished && elapsed < Duration::from_millis(800),
        "focus read exceeded overall deadline ({elapsed:?})"
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("timed out"));
    assert_eq!(request["params"]["pane_id"], "p-b");
}

#[cfg(unix)]
#[test]
fn silent_focus_server_times_out_without_retrying_another_target() {
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::UnixListener;
    use std::time::{Duration, Instant};

    let socket = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-silent-{}.sock", std::process::id()));
    let listener = UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let fake = fake_herdr();
    let log = fake.with_extension("log");
    let mut child = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_TEST_LOG", &log)
        .env("HERDR_SOCKET_PATH", &socket)
        .env("HERDR_PANE_ID", "p-self")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"\r").unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    let stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break fixture_stream(stream),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => panic!("no focus request before deadline: {e}"),
        }
    };
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line).unwrap();
    let request: serde_json::Value = serde_json::from_str(&line).unwrap();
    // Keep the connection open, but never send a reply.
    let expired = loop {
        if child.try_wait().unwrap().is_some() {
            break false;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            break true;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        "pane list\napi snapshot\n"
    );
    std::fs::remove_file(log).unwrap();
    std::fs::remove_file(fake).unwrap();
    std::fs::remove_file(socket).unwrap();
    assert!(!expired, "focus read hung until test watchdog killed it");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("timed out"));
    assert_eq!(
        request,
        serde_json::json!({"id":"crossroads-focus","method":"pane.focus","params":{"pane_id":"p-b"}})
    );
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[cfg(unix)]
#[test]
fn non_select_keys_and_no_matches_never_focus() {
    for input in [b"fcodex\rq".as_slice(), b"fnomatch\r\r", b"q", b"\x1b"] {
        let (output, request) = no_focus_case(input);
        assert!(output.status.success());
        assert!(request.is_none(), "unexpected request: {request:?}");
    }
}

#[cfg(unix)]
#[test]
fn alt_q_in_search_is_ignored_until_piped_input_eof_without_focus() {
    let (output, request) = no_focus_case(b"fcodex\x1bq");
    assert!(output.status.success());
    assert!(request.is_none(), "unexpected request: {request:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Search: codex"), "{text}");
    assert!(
        !text.contains("Search: codexq"),
        "Alt+q must not add text: {text}"
    );
    assert_eq!(
        text.lines().last(),
        Some("  Enter/Esc: panes  Backspace: erase"),
        "EOF ended the process while it was still in search, not select"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn input_protocol_pty_checks_escape_and_probe_without_eof() {
    // Deliberately partial: full keymap and hint PTYs are separate mandatory
    // release gates. See docs/keymaps.md, Local verification.
    let output = isolated_command("python3")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/pty_keymaps.py"))
        .arg(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .arg("--input-protocol")
        .output()
        .expect("python3 with Linux PTY standard library");
    print!("{}", String::from_utf8_lossy(&output.stdout));
    assert!(
        output.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(unix)]
fn fake_herdr() -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let path = std::path::Path::new("/tmp/opencode").join(format!(
        "crossroads-test-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\nif [ \"$1 $2\" = 'worktree list' ]; then echo '{{\"result\":{{\"type\":\"worktree_list\",\"worktrees\":[]}}}}'; exit; fi\nprintf '%s\\n' \"$1 $2\" >> \"$CROSSROADS_TEST_LOG\"\n[ \"$1 $2\" = 'api snapshot' ] || exit 9\ncat '{}'\n",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/topology.json")
        ),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
    path
}

#[test]
fn plugin_pane_title_is_parsed_from_manifest() {
    let output = isolated_command("python3")
        .args(["-c", "import tomllib,sys; p=tomllib.load(open(sys.argv[1], 'rb')); assert p['name'] == 'Herdr Crossroads'; assert p['panes'][0]['id'] == 'crossroads'; assert p['panes'][0]['title'] == 'Herdr Crossroads'", concat!(env!("CARGO_MANIFEST_DIR"), "/herdr-plugin.toml")])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn status_colors_config_defaults_partial_override_and_invalid_files() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    // Exercise a long source path regardless of the current PID's digit count.
    let base = std::path::Path::new("/tmp/opencode").join(format!(
        "crossroads-colors-{:010}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&base).unwrap();
    let fake = fake_herdr();
    let log = fake.with_extension("log");
    let run = |config: Option<&str>, columns: &str| {
        match config {
            Some(contents) => std::fs::write(base.join("status-colors.json"), contents).unwrap(),
            None => {
                let _ = std::fs::remove_file(base.join("status-colors.json"));
            }
        }
        isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
            .env("HERDR_BIN_PATH", &fake)
            .env("CROSSROADS_TEST_LOG", &log)
            .env("HERDR_PLUGIN_CONFIG_DIR", &base)
            .env("HERDR_PANE_ID", "p-self")
            .env("COLUMNS", columns)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    let missing = run(None, "80");
    assert!(missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stdout).contains("Claude | working"));
    let partial = run(Some(r##"{"working":"#123ABC"}"##), "80");
    assert!(
        partial.status.success(),
        "{}",
        String::from_utf8_lossy(&partial.stderr)
    );
    let text = String::from_utf8_lossy(&partial.stdout);
    assert!(
        text.contains("Claude | working") && text.contains("codex | idle"),
        "{text}"
    );
    let source = format!(
        "status-colors.json  {}",
        base.join("status-colors.json").display()
    );
    for invalid in [
        "{",
        "[]",
        r##"{"working":"red"}"##,
        r##"{"working":"#123abz"}"##,
        r##"{"other":"#123ABC"}"##,
    ] {
        let result = run(Some(invalid), "200");
        assert!(result.status.success(), "{invalid}");
        let text = String::from_utf8_lossy(&result.stdout);
        assert!(
            text.starts_with("ERROR:") && !text.contains("Agent/Pane Name"),
            "{invalid}: {text}"
        );
        assert!(
            text.contains("Status colors")
                && text.lines().nth(1) == Some(source.as_str())
                && text.matches("status-colors.json").count() == 2
                && text.matches(&base.display().to_string()).count() == 1,
            "{invalid}: {text}"
        );
    }
    std::fs::remove_file(base.join("status-colors.json")).unwrap();
    std::fs::create_dir(base.join("status-colors.json")).unwrap();
    let unreadable = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env("HERDR_PLUGIN_CONFIG_DIR", &base)
        .env("COLUMNS", "200")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(unreadable.status.success());
    let text = String::from_utf8_lossy(&unreadable.stdout);
    assert!(
        text.starts_with("ERROR:")
            && text.contains("Status colors IO")
            && text.contains("directory"),
        "{text}"
    );
    assert!(
        text.lines().nth(1) == Some(source.as_str())
            && text.matches("status-colors.json").count() == 2
            && !text.contains("Agent/Pane Name"),
        "{text}"
    );
    std::fs::remove_file(log).unwrap();
    std::fs::remove_file(fake).unwrap();
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn starts_with_eof_and_exits_successfully() {
    let fake = fake_herdr();
    let log = fake.with_extension("log");
    let output = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env_remove("HERDR_SOCKET_PATH")
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_TEST_LOG", &log)
        .env("HERDR_PANE_ID", "p-self")
        .env("COLUMNS", "65")
        .stdin(Stdio::null())
        .output()
        .expect("start the crossroads executable");
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "api snapshot\n");
    std::fs::remove_file(log).unwrap();
    std::fs::remove_file(fake).unwrap();

    assert!(output.status.success(), "status: {}", output.status);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        !text.contains("\x1b[?25"),
        "piped output changed cursor: {text}"
    );
    assert!(
        text.contains("Claude") && text.contains("codex") && text.contains("pane 3"),
        "{text}"
    );
    assert!(!text.contains("p-self"), "{text}");
    assert!(
        text.find("Claude") < text.find("pane 3") && text.find("pane 3") < text.find("codex"),
        "{text}"
    );
    assert!(
        text.contains("Claude")
            && text.contains("Workspace")
            && text.contains("Agent/Pane Name")
            && !text.contains("p-b"),
        "{text}"
    );
}

#[cfg(unix)]
#[test]
fn startup_marks_only_linked_workspace_by_id_and_does_not_requery_on_search() {
    use std::os::unix::fs::PermissionsExt;
    let base = std::path::Path::new("/tmp/opencode")
        .join(format!("crossroads-worktree-{}", std::process::id()));
    std::fs::create_dir(&base).unwrap();
    let fake = base.join("herdr");
    let log = base.join("calls.log");
    std::fs::write(&fake, format!(r#"#!/bin/sh
printf '%s\n' "$*" >> "$CROSSROADS_TEST_LOG"
if [ "$*" = 'api snapshot' ]; then cat '{}'; exit; fi
if [ "$*" = 'worktree list --workspace w1' ]; then
  printf '%s\n' '{{"result":{{"type":"worktree_list","worktrees":[{{"is_linked_worktree":false,"open_workspace_id":"w1","branch":"main","path":"/private/not-for-display"}},{{"is_linked_worktree":true,"open_workspace_id":"w2","branch":"feature/demo","path":"/private/not-for-display"}}]}}}}'
  exit
fi
exit 9
"#, concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/topology.json"))).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
    let output = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env_remove("HERDR_SOCKET_PATH")
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_TEST_LOG", &log)
        .env("HERDR_PANE_ID", "p-self")
        .env("COLUMNS", "120")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            child.stdin.take().unwrap().write_all(b"fcodexq\x1bq")?;
            child.wait_with_output()
        })
        .unwrap();
    let calls = std::fs::read_to_string(&log).unwrap();
    std::fs::remove_dir_all(base).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("↳ Same (feature/demo)"), "{text}");
    assert!(
        text.lines()
            .any(|line| line.contains("Claude") && line.contains("Same") && !line.contains('↳')),
        "{text}"
    );
    assert!(!text.contains("/private/not-for-display"), "{text}");
    assert_eq!(calls, "api snapshot\nworktree list --workspace w1\n");
}

#[cfg(unix)]
#[test]
fn failed_or_invalid_worktree_lookup_falls_back_to_plain_workspace_names() {
    use std::os::unix::fs::PermissionsExt;
    for (suffix, response) in [("error", "exit 9"), ("invalid", "printf 'invalid json\\n'")] {
        let base = std::path::Path::new("/tmp/opencode").join(format!(
            "crossroads-worktree-{}-{suffix}",
            std::process::id()
        ));
        std::fs::create_dir(&base).unwrap();
        let fake = base.join("herdr");
        let log = base.join("calls.log");
        std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$CROSSROADS_TEST_LOG\"\nif [ \"$*\" = 'api snapshot' ]; then cat '{}'; exit; fi\n{response}\n", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/topology.json"))).unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o700)).unwrap();
        let output = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
            .env_remove("HERDR_SOCKET_PATH")
            .env("HERDR_BIN_PATH", &fake)
            .env("CROSSROADS_TEST_LOG", &log)
            .env("HERDR_PANE_ID", "p-self")
            .env("COLUMNS", "120")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let calls = std::fs::read_to_string(&log).unwrap();
        std::fs::remove_dir_all(base).unwrap();
        assert!(
            output.status.success(),
            "{suffix}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(
            text.contains("Same") && text.contains("Claude") && text.contains("codex"),
            "{text}"
        );
        assert!(!text.contains('↳'), "{text}");
        assert_eq!(
            calls,
            "api snapshot\nworktree list --workspace w1\nworktree list --workspace w2\n"
        );
    }
}

#[test]
fn closes_after_q_in_select() {
    let fake = fake_herdr();
    let log = fake.with_extension("log");
    let mut child = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env_remove("HERDR_SOCKET_PATH")
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_TEST_LOG", &log)
        .env("HERDR_PANE_ID", "p-self")
        .env("COLUMNS", "65")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start the crossroads executable");
    child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(b"q")
        .expect("send q");
    let output = child.wait_with_output().expect("wait for crossroads");
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "api snapshot\n");
    std::fs::remove_file(log).unwrap();
    std::fs::remove_file(fake).unwrap();

    assert!(output.status.success(), "status: {}", output.status);
    let text = String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("/ ", "/");
    let actions = text.replace(" · ", " ");
    assert!(
        actions.contains("j/↓: ↓pane k/↑: ↑pane h/←: ↑tab l/→: ↓tab Tab: ↓ws Shift+Tab: ↑ws"),
        "{text}"
    );
    assert!(
        actions.ends_with("Enter: focus Esc: exit ?: keys a: agents"),
        "{text}"
    );
}

#[test]
fn search_updates_on_each_character_and_returns_to_selection() {
    let fake = fake_herdr();
    let log = fake.with_extension("log");
    let output = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env_remove("HERDR_SOCKET_PATH")
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_TEST_LOG", &log)
        .env("HERDR_PANE_ID", "p-self")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            child.stdin.take().unwrap().write_all(b"fcodexq\rq")?;
            child.wait_with_output()
        })
        .unwrap();
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "api snapshot\n");
    std::fs::remove_file(log).unwrap();
    std::fs::remove_file(fake).unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.contains("Search: c") && text.contains("Search: codex"),
        "{text}"
    );
    assert!(
        text.contains("Search: codexq") && text.contains("No matching panes"),
        "{text}"
    );
    assert!(output.status.success());
}

#[test]
fn esc_in_select_closes_on_piped_input_eof() {
    let fake = fake_herdr();
    let log = fake.with_extension("log");
    let mut child = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env_remove("HERDR_SOCKET_PATH")
        .env("HERDR_BIN_PATH", &fake)
        .env("CROSSROADS_TEST_LOG", &log)
        .env("HERDR_PANE_ID", "p-self")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.as_mut().unwrap().write_all(b"\x1b").unwrap();
    // An EOF flushes an unambiguous trailing Esc on non-TTY stdin.
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "api snapshot\n");
    std::fs::remove_file(log).unwrap();
    std::fs::remove_file(fake).unwrap();
    let text = String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("/ ", "/");
    let actions = text.replace(" · ", " ");
    assert!(
        actions.contains("j/↓: ↓pane k/↑: ↑pane h/←: ↑tab l/→: ↓tab Tab: ↓ws Shift+Tab: ↑ws"),
        "{text}"
    );
    assert!(
        actions.ends_with("Enter: focus Esc: exit ?: keys a: agents"),
        "{text}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn thousand_rows_pty_keypress_latency() {
    let output = isolated_command("python3")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/pty_latency.py"))
        .arg(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .output()
        .expect("python3 with Linux PTY standard library");
    print!("{}", String::from_utf8_lossy(&output.stdout));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn narrow_raw_pty_screen_keeps_rows_and_footer_readable() {
    let output = isolated_command("python3")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/pty_render.py"))
        .arg(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .output()
        .expect("python3 with Linux PTY standard library");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_cli_reports_error_without_rendering_a_table() {
    let output = isolated_command(env!("CARGO_BIN_EXE_herdr-crossroads"))
        .env("HERDR_BIN_PATH", "/nonexistent/herdr-crossroads-test")
        .stdin(Stdio::null())
        .output()
        .expect("start the crossroads executable");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}
