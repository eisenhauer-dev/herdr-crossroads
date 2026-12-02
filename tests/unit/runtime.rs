#[cfg(unix)]
#[path = "runtime/live_status.rs"]
mod live_status;

#[test]
fn mouse_detected_resize_consumes_only_modal_left_press_as_dismissal() {
    use crate::input::{Key, Mouse, MouseButton};
    use crate::runtime::RuntimeInput;
    use crate::selection::{Hit, TableView, Ui};
    use crate::test_support::SNAPSHOT;
    use crate::topology::rows;

    for (modal, size, button, consumed, still_modal) in [
        (true, (80, 16), MouseButton::Left, true, false),
        (true, (79, 15), MouseButton::Left, true, false),
        (true, (80, 15), MouseButton::Left, false, true),
        (true, (80, 16), MouseButton::Release, true, true),
        (true, (80, 16), MouseButton::Motion, true, true),
        (true, (80, 16), MouseButton::WheelUp, true, true),
        (true, (80, 16), MouseButton::WheelDown, true, true),
        (false, (80, 16), MouseButton::Left, true, false),
    ] {
        let mut ui = Ui::new(rows(SNAPSHOT, Some("p-self"), 80).unwrap());
        ui.popup_size = Some((80, 15));
        ui.terminal_frame(80, 15);
        let point = |ui: &Ui, target: Hit| {
            ui.mouse
                .borrow()
                .hits
                .iter()
                .find(|(_, _, _, hit)| *hit == target)
                .map(|&(x, y, _, _)| (x, y))
                .unwrap()
        };
        let (x, y) = if modal {
            let (x, y) = point(&ui, Hit::ModeBadge);
            assert_eq!(
                ui.key(Key::Mouse(Mouse {
                    x,
                    y,
                    button: MouseButton::Left
                })),
                None
            );
            ui.terminal_frame(80, 15);
            point(&ui, Hit::ModeOption(TableView::Agent))
        } else {
            point(&ui, Hit::Pane("p-b".into()))
        };
        let original_selection = ui.selected.clone();
        let (_, rx) = std::sync::mpsc::channel();
        assert_eq!(
            RuntimeInput::new(Default::default())
                .resize(&mut ui, &rx, size, Some(Mouse { x, y, button }), |_| Ok(()))
                .unwrap(),
            consumed
        );
        assert_eq!(ui.popup_size, Some(size));
        assert_eq!(
            ui.mode_menu_modal(),
            still_modal,
            "{modal:?} {size:?} {button:?}"
        );
        assert_eq!(ui.table_view, TableView::Select);
        assert_eq!(ui.selected, original_selection);
        assert!(!ui.closed);
        let repaint = ui.terminal_frame(size.0, size.1);
        assert_eq!(repaint.contains("✓ Panes"), still_modal && !consumed);
        assert_eq!(
            repaint.contains("dismiss mode menu"),
            still_modal && consumed
        );
    }
}

#[cfg(any(unix, windows))]
#[derive(PartialEq, Eq)]
enum Continuation {
    Usual,
    DuringRedraw,
    AfterRedraw,
    EntireReportAfterRedraw,
    EntireReportBeforeTimeout,
    DecodedEscapeAfterRedraw,
}

#[cfg(any(unix, windows))]
fn modal_report_across_resize(
    size: (usize, usize),
    split: Option<usize>,
    detector: Option<crate::input::Mouse>,
    continuation: Continuation,
) {
    use crate::input::{Key, Mouse, MouseButton};
    use crate::runtime::RuntimeInput;
    use crate::selection::{Hit, TableView, Ui};
    use crate::test_support::SNAPSHOT;
    use crate::topology::rows;

    let mut ui = Ui::new(rows(SNAPSHOT, Some("p-self"), 80).unwrap());
    let initial = (80, 16);
    ui.popup_size = Some(initial);
    let point = |ui: &Ui, target: Hit| {
        ui.mouse
            .borrow()
            .hits
            .iter()
            .find(|(_, _, _, hit)| *hit == target)
            .map(|&(x, y, _, _)| (x, y))
            .unwrap()
    };
    let press = |ui: &Ui, target| {
        let (x, y) = point(ui, target);
        Mouse {
            x,
            y,
            button: MouseButton::Left,
        }
    };
    ui.terminal_frame(initial.0, initial.1);
    let (pane_x, pane_y) = point(&ui, Hit::Pane("p-b".into()));
    assert_eq!(ui.key(Key::Mouse(press(&ui, Hit::ModeBadge))), None);
    ui.terminal_frame(initial.0, initial.1);
    let original_selection = ui.selected.clone();
    let Mouse { x, y, .. } = press(&ui, Hit::ModeOption(TableView::Agent));
    let report = format!("\x1b[<0;{};{}M", x + 1, y + 1);
    let (tx, rx) = std::sync::mpsc::channel();
    let mut input = RuntimeInput::new(Default::default());
    let delivered = split.is_some();
    let split = split.unwrap_or_default();
    for &byte in &report.as_bytes()[..split] {
        assert_eq!(input.feed(byte, &ui), None);
    }
    let queued_end = if !delivered {
        0
    } else if continuation != Continuation::Usual {
        split
    } else if split == 0 {
        report.len()
    } else {
        split + 1
    };
    for &byte in &report.as_bytes()[split..queued_end] {
        tx.send(Some(byte)).unwrap();
    }
    let mut repainted = false;
    input
        .resize(&mut ui, &rx, size, detector, |ui| {
            repainted = true;
            let frame = ui.terminal_frame(size.0, size.1);
            assert!(!frame.contains("✓ Panes"));
            assert!(frame.contains("dismiss mode menu"), "{frame}");
            if continuation == Continuation::DuringRedraw {
                for &byte in &report.as_bytes()[split..] {
                    tx.send(Some(byte)).unwrap();
                }
            }
            if delivered && split == 0 && continuation == Continuation::Usual {
                // Another old press and keyboard input must not reach the
                // underlying popup after the first queued press dismisses.
                for byte in format!("\x1b[<0;{};{}Maq\x1b", pane_x + 1, pane_y + 1).bytes() {
                    tx.send(Some(byte)).unwrap();
                }
            }
            Ok(())
        })
        .unwrap();
    assert!(repainted);
    if continuation == Continuation::DecodedEscapeAfterRedraw {
        let escape = b"\x1b[27u";
        for byte in escape
            .iter()
            .copied()
            .chain(format!("\x1b[<0;{};{}M", pane_x + 1, pane_y + 1).bytes())
        {
            tx.send(Some(byte)).unwrap();
        }
        let key = (0..escape.len())
            .filter_map(|_| input.feed(rx.try_recv().unwrap().unwrap(), &ui))
            .last();
        assert_eq!(key, Some(Key::Esc));
        input
            .dispatch_key(
                &mut ui,
                &rx,
                key.unwrap(),
                || size,
                |ui, key| {
                    assert_eq!(ui.key(key), None);
                    ui.terminal_frame(size.0, size.1);
                    Ok(())
                },
            )
            .unwrap();
        assert!(!ui.mode_menu_modal(), "Kitty Escape did not dismiss");
    }
    let entire_report_after_redraw = matches!(
        continuation,
        Continuation::EntireReportAfterRedraw | Continuation::EntireReportBeforeTimeout
    );
    let queued_end = if entire_report_after_redraw {
        assert_eq!(input.feed(27, &ui), None);
        1
    } else {
        queued_end
    };
    if continuation != Continuation::DuringRedraw {
        for &byte in &report.as_bytes()[queued_end..] {
            tx.send(Some(byte)).unwrap();
        }
    }
    if entire_report_after_redraw {
        for byte in format!("\x1b[<0;{};{}M", pane_x + 1, pane_y + 1).bytes() {
            tx.send(Some(byte)).unwrap();
        }
    }
    if !matches!(
        continuation,
        Continuation::Usual
            | Continuation::EntireReportBeforeTimeout
            | Continuation::DecodedEscapeAfterRedraw
    ) {
        let after_deadline = std::time::Instant::now() + std::time::Duration::from_millis(101);
        assert!(
            !input.escape_timeout_due(after_deadline, &rx, &ui),
            "queued report must take precedence over the Escape timeout"
        );
    }
    let process = |input: &mut RuntimeInput, ui: &mut Ui, size: (usize, usize)| {
        while let Some(byte) = input
            .pop_buffered()
            .or_else(|| rx.try_recv().ok().flatten())
        {
            let Some(key) = input.feed(byte, ui) else {
                continue;
            };
            if let Key::Mouse(event) = key {
                if input
                    .resize(ui, &rx, size, Some(event), |ui| {
                        ui.terminal_frame(size.0, size.1);
                        Ok(())
                    })
                    .unwrap()
                {
                    continue;
                }
            }
            assert_eq!(ui.key(key), None);
            ui.terminal_frame(size.0, size.1);
        }
    };
    process(&mut input, &mut ui, size);
    assert_eq!(
        ui.table_view,
        TableView::Select,
        "stale click switched view"
    );
    assert!(!ui.mode_menu_modal(), "stale click did not dismiss");
    assert_eq!(input.flush(ui.mode_menu_modal()), None);
    assert_eq!(ui.selected, original_selection);
    assert!(!ui.closed);

    let fresh_size = if size.1 < 15 { initial } else { size };
    input
        .resize(&mut ui, &rx, fresh_size, None, |ui| {
            ui.terminal_frame(fresh_size.0, fresh_size.1);
            Ok(())
        })
        .unwrap();
    let queue_press = |ui: &Ui, target| {
        let Mouse { x, y, .. } = press(ui, target);
        for byte in format!("\x1b[<0;{};{}M", x + 1, y + 1).bytes() {
            tx.send(Some(byte)).unwrap();
        }
    };
    queue_press(&ui, Hit::ModeBadge);
    process(&mut input, &mut ui, fresh_size);
    assert!(ui.mode_menu_modal());
    for &byte in b"a\r\x1b" {
        tx.send(Some(byte)).unwrap();
    }
    process(&mut input, &mut ui, fresh_size);
    assert!(ui.mode_menu_modal());
    assert_eq!(input.flush(ui.mode_menu_modal()), Some(Key::Esc));
    assert_eq!(ui.key(Key::Esc), None);
    assert!(!ui.mode_menu_modal());
    ui.terminal_frame(fresh_size.0, fresh_size.1);
    queue_press(&ui, Hit::ModeBadge);
    process(&mut input, &mut ui, fresh_size);
    queue_press(&ui, Hit::ModeOption(TableView::Agent));
    process(&mut input, &mut ui, fresh_size);
    assert_eq!(ui.table_view, TableView::Agent);
    assert!(!ui.mode_menu_modal());
    assert!(!ui.closed);
}

#[cfg(any(unix, windows))]
#[test]
fn periodic_resize_rejects_in_flight_and_queued_modal_coordinates() {
    for split in [4, 1, 0] {
        modal_report_across_resize((80, 17), Some(split), None, Continuation::Usual);
    }
}

#[test]
#[cfg(any(unix, windows))]
fn periodic_resize_rejects_modal_press_first_delivered_after_repaint() {
    modal_report_across_resize((80, 17), None, None, Continuation::Usual);
}

#[test]
#[cfg(any(unix, windows))]
fn resize_redraw_past_deadline_processes_buffered_mouse_continuation_first() {
    modal_report_across_resize((80, 17), Some(1), None, Continuation::DuringRedraw);
}

#[test]
#[cfg(any(unix, windows))]
fn resize_timeout_checks_for_mouse_continuation_queued_after_redraw() {
    modal_report_across_resize((80, 17), Some(1), None, Continuation::AfterRedraw);
}

#[test]
#[cfg(any(unix, windows))]
fn resize_timeout_preserves_modal_report_started_after_redraw() {
    modal_report_across_resize(
        (80, 17),
        Some(0),
        None,
        Continuation::EntireReportAfterRedraw,
    );
}

#[test]
#[cfg(any(unix, windows))]
fn resize_menu_dismissal_protects_second_queued_press_before_timeout() {
    modal_report_across_resize(
        (80, 17),
        Some(0),
        None,
        Continuation::EntireReportBeforeTimeout,
    );
}

#[test]
#[cfg(any(unix, windows))]
fn decoded_escape_dismissal_after_resize_fences_queued_pane_press() {
    modal_report_across_resize((80, 17), None, None, Continuation::DecodedEscapeAfterRedraw);
}

fn fresh_dismissal_after_partial_sequence(prefix: &[u8], click: bool, resized: bool) {
    use crate::input::{Key, Mouse, MouseButton};
    use crate::runtime::RuntimeInput;
    use crate::selection::{Hit, TableView, Ui};
    use crate::test_support::ui;
    use std::time::{Duration, Instant};

    let mut ui = ui();
    let initial = (80, 16);
    ui.popup_size = Some(initial);
    ui.terminal_frame(initial.0, initial.1);
    let press = |ui: &Ui, target| {
        let hits = ui.mouse.borrow();
        let &(x, y, _, _) = hits.hits.iter().find(|hit| hit.3 == target).unwrap();
        Mouse {
            x,
            y,
            button: MouseButton::Left,
        }
    };
    assert_eq!(ui.key(Key::Mouse(press(&ui, Hit::ModeBadge))), None);
    ui.terminal_frame(initial.0, initial.1);
    assert!(ui.mode_menu_open());
    let pane = press(&ui, Hit::Pane("p-a".into()));
    assert!(!ui.mouse.borrow().hits.iter().any(|(x, y, width, hit)| {
        matches!(hit, Hit::ModeOption(_)) && *y == pane.y && (*x..x + width).contains(&pane.x)
    }));
    let selection = ui.selected.clone();
    let size = if resized { (80, 17) } else { initial };
    let repaint = |ui: &Ui| {
        ui.terminal_frame(size.0, size.1);
        Ok(())
    };
    let (tx, rx) = std::sync::mpsc::channel();
    let mut input = RuntimeInput::new(Default::default());
    if resized {
        assert!(input
            .resize(&mut ui, &rx, size, None, |ui| {
                repaint(ui)?;
                tx.send(Some(b'q')).unwrap();
                Ok(())
            })
            .unwrap());
        let queued = input.pop_buffered().unwrap();
        assert_eq!(input.feed(queued, &ui), None);
        assert_eq!(input.pop_buffered(), None);
    }
    assert!(ui.mode_menu_modal());
    assert_eq!(ui.mode_menu_open(), !resized);

    for &byte in prefix {
        assert_eq!(input.feed(byte, &ui), None);
    }
    let after_timeout = || Instant::now() + Duration::from_millis(101);
    assert_eq!(
        input.escape_timeout_due(after_timeout(), &rx, &ui),
        !resized
    );
    assert!(ui.mode_menu_modal());

    let dispatch = |ui: &mut Ui, key| {
        assert_eq!(ui.key(key), None, "dismissal must not focus a pane");
        repaint(ui)
    };
    if click {
        let report = format!("\x1b[<0;{};{}M", pane.x + 1, pane.y + 1);
        let decoded: Vec<_> = report
            .bytes()
            .filter_map(|byte| input.feed(byte, &ui))
            .collect();
        assert_eq!(decoded, [Key::Mouse(pane)], "first fresh left report");
        let consumed = input
            .resize(&mut ui, &rx, size, Some(pane), repaint)
            .unwrap();
        assert_eq!(consumed, resized);
        if !consumed {
            input
                .dispatch_key(&mut ui, &rx, decoded[0], || size, dispatch)
                .unwrap();
        }
    } else {
        let before_escape = Instant::now();
        assert_eq!(input.feed(27, &ui), None);
        assert!(!input.escape_timeout_due(before_escape, &rx, &ui));
        assert!(
            input.escape_timeout_due(after_timeout(), &rx, &ui),
            "fresh standalone Esc must start its own timeout"
        );
        let key = input.flush(ui.mode_menu_modal());
        assert_eq!(key, Some(Key::Esc));
        input
            .dispatch_key(&mut ui, &rx, key.unwrap(), || size, dispatch)
            .unwrap();
    }
    assert!(!ui.mode_menu_modal());
    assert_eq!(ui.table_view, TableView::Select);
    assert_eq!(ui.selected, selection);
    assert!(!ui.closed);
}

#[test]
fn fresh_escape_dismisses_resized_menu_after_partial_csi() {
    fresh_dismissal_after_partial_sequence(b"\x1b[", false, true);
}

#[test]
fn fresh_escape_dismisses_resized_menu_after_partial_ss3() {
    fresh_dismissal_after_partial_sequence(b"\x1bO", false, true);
}

#[test]
fn fresh_left_report_dismisses_resized_menu_after_partial_csi() {
    fresh_dismissal_after_partial_sequence(b"\x1b[", true, true);
}

#[test]
fn fresh_left_report_dismisses_resized_menu_after_partial_ss3() {
    fresh_dismissal_after_partial_sequence(b"\x1bO", true, true);
}

#[test]
fn fresh_escape_dismisses_open_menu_after_partial_csi() {
    fresh_dismissal_after_partial_sequence(b"\x1b[", false, false);
}

#[test]
fn fresh_escape_dismisses_open_menu_after_partial_ss3() {
    fresh_dismissal_after_partial_sequence(b"\x1bO", false, false);
}

#[test]
fn fresh_left_report_dismisses_open_menu_after_partial_csi() {
    fresh_dismissal_after_partial_sequence(b"\x1b[", true, false);
}

#[test]
fn fresh_left_report_dismisses_open_menu_after_partial_ss3() {
    fresh_dismissal_after_partial_sequence(b"\x1bO", true, false);
}

fn modal_escape_fences_pane_press(escape: &[u8], measured: (usize, usize), in_flight: bool) {
    use crate::input::{Key, Mouse, MouseButton};
    use crate::runtime::RuntimeInput;
    use crate::selection::{Hit, TableView, Ui};
    use crate::test_support::ui;
    use std::time::{Duration, Instant};

    let mut ui = ui();
    let initial = (80, 16);
    let measure_size = || measured;
    ui.popup_size = Some(initial);
    let repaint = |ui: &Ui| {
        let (width, height) = ui.popup_size.unwrap();
        ui.terminal_frame(width, height);
        Ok(())
    };
    let press = |ui: &Ui, target| {
        let hits = ui.mouse.borrow();
        let &(x, y, _, _) = hits.hits.iter().find(|hit| hit.3 == target).unwrap();
        Mouse {
            x,
            y,
            button: MouseButton::Left,
        }
    };
    repaint(&ui).unwrap();
    let pane_press = press(&ui, Hit::Pane("p-b".into()));
    assert_eq!(ui.key(Key::Mouse(press(&ui, Hit::ModeBadge))), None);
    repaint(&ui).unwrap();

    let (tx, rx) = std::sync::mpsc::channel();
    let queue = |Mouse { x, y, .. }| {
        for byte in format!("\x1b[<0;{};{}M", x + 1, y + 1).bytes() {
            tx.send(Some(byte)).unwrap();
        }
    };
    let mut input = RuntimeInput::new(Default::default());
    let mut key = escape
        .iter()
        .filter_map(|&byte| input.feed(byte, &ui))
        .last();
    if in_flight {
        assert_eq!(key, None, "raw Escape must still be pending");
        queue(pane_press);
        let prefix = rx.try_recv().unwrap().unwrap();
        assert_eq!(prefix, 27);
        key = input.feed(prefix, &ui);
    } else if escape == b"\x1b" {
        assert!(input.escape_timeout_due(Instant::now() + Duration::from_millis(101), &rx, &ui));
        key = input.flush(ui.mode_menu_modal());
    }
    assert_eq!(key, Some(Key::Esc));
    assert_eq!(ui.popup_size, Some(initial));
    assert!(ui.mode_menu_open());
    if !in_flight {
        // For timed-out Esc the report arrives just after timeout arbitration.
        queue(pane_press);
    }

    let mut focus = None;
    let mut dispatch = |ui: &mut Ui, key| {
        if let Some(id) = ui.key(key) {
            focus = Some(id);
        }
        repaint(ui)
    };
    input
        .dispatch_key(&mut ui, &rx, key.unwrap(), measure_size, &mut dispatch)
        .unwrap();
    assert!(!ui.mode_menu_modal());
    assert_eq!(ui.popup_size, Some(measure_size()));
    input
        .resize(&mut ui, &rx, measure_size(), None, repaint)
        .unwrap();
    assert_eq!(press(&ui, Hit::Pane("p-b".into())), pane_press);
    let process = |input: &mut RuntimeInput, ui: &mut Ui, dispatch: &mut _| {
        while let Some(byte) = input
            .pop_buffered()
            .or_else(|| rx.try_recv().ok().flatten())
        {
            let Some(key @ Key::Mouse(mouse)) = input.feed(byte, ui) else {
                continue;
            };
            if !input
                .resize(ui, &rx, measure_size(), Some(mouse), repaint)
                .unwrap()
            {
                input
                    .dispatch_key(ui, &rx, key, measure_size, &mut *dispatch)
                    .unwrap();
            }
        }
    };
    process(&mut input, &mut ui, &mut dispatch);
    assert_eq!(ui.table_view, TableView::Select);
    assert!(!ui.closed, "stale pane press activated after modal Escape");

    queue(press(&ui, Hit::ModeBadge));
    process(&mut input, &mut ui, &mut dispatch);
    queue(press(&ui, Hit::ModeOption(TableView::Agent)));
    process(&mut input, &mut ui, &mut dispatch);
    assert_eq!(ui.table_view, TableView::Agent);
    assert!(!ui.mode_menu_modal());
    assert_eq!(focus, None);
}

#[test]
fn decoded_modal_escape_before_size_poll_fences_pane_press() {
    modal_escape_fences_pane_press(b"\x1b[27u", (80, 17), false);
}

#[test]
fn timed_out_modal_escape_before_size_poll_fences_pane_press() {
    modal_escape_fences_pane_press(b"\x1b", (80, 17), false);
}

#[test]
fn pending_modal_escape_fences_in_flight_pane_press_without_resize() {
    modal_escape_fences_pane_press(b"\x1b", (80, 16), true);
}

#[test]
fn modal_timeout_consumes_late_mouse_tail_after_resize_repaint() {
    modal_timeout_consumes_late_mouse_tail(true);
}

#[test]
fn modal_timeout_consumes_late_mouse_tail_without_resize() {
    modal_timeout_consumes_late_mouse_tail(false);
}

#[test]
fn fresh_bracket_and_action_dispatch_in_order_after_modal_escape_timeout() {
    use crate::input::{Key, Mouse, MouseButton};
    use crate::keymap::Keymap;
    use crate::runtime::RuntimeInput;
    use crate::selection::Hit;
    use crate::test_support::ui;
    use std::time::{Duration, Instant};

    for (bytes, action) in [
        (b"[\r".as_slice(), Key::Enter),
        (b"[q", Key::Char('q')),
        (b"[\x1b[13u", Key::Enter),
    ] {
        let mut ui = ui();
        let (keymap, errors) = Keymap::parse(r#"{"select":{"previous_row":["["]}}"#);
        assert!(errors.is_empty(), "{errors:?}");
        ui.keymap = keymap;
        let size = (80, 16);
        ui.popup_size = Some(size);
        ui.terminal_frame(size.0, size.1);
        let (x, y) = {
            let hits = ui.mouse.borrow();
            let &(x, y, _, _) = hits
                .hits
                .iter()
                .find(|hit| hit.3 == Hit::ModeBadge)
                .unwrap();
            (x, y)
        };
        assert_eq!(
            ui.key(Key::Mouse(Mouse {
                x,
                y,
                button: MouseButton::Left,
            })),
            None
        );
        assert!(ui.mode_menu_modal());
        let (tx, rx) = std::sync::mpsc::channel();
        let mut input = RuntimeInput::new(Default::default());
        assert_eq!(input.feed(27, &ui), None);
        assert!(input.escape_timeout_due(Instant::now() + Duration::from_millis(101), &rx, &ui));
        let key = input.flush(ui.mode_menu_modal());
        assert_eq!(key, Some(Key::Esc));
        input
            .dispatch_key(
                &mut ui,
                &rx,
                key.unwrap(),
                || size,
                |ui, key| {
                    assert_eq!(ui.key(key), None);
                    ui.terminal_frame(size.0, size.1);
                    Ok(())
                },
            )
            .unwrap();
        assert!(!ui.mode_menu_modal());
        assert!(!ui.closed);
        let original_selection = ui.selected.clone();

        let mut dispatched = Vec::new();
        let mut focused = None;
        for &byte in bytes {
            tx.send(Some(byte)).unwrap();
        }
        while let Some(byte) = input
            .pop_buffered()
            .or_else(|| rx.try_recv().ok().flatten())
        {
            if let Some(key) = input.feed(byte, &ui) {
                input
                    .dispatch_key(
                        &mut ui,
                        &rx,
                        key,
                        || size,
                        |ui, key| {
                            dispatched.push(key);
                            focused = ui.key(key);
                            Ok(())
                        },
                    )
                    .unwrap();
            }
        }
        assert_eq!(dispatched, [Key::Char('['), action]);
        assert_ne!(ui.selected, original_selection);
        assert!(ui.closed);
        if action == Key::Enter {
            assert_eq!(focused, ui.selected);
        } else {
            assert_eq!(focused, None);
        }
    }
}

fn modal_timeout_consumes_late_mouse_tail(resized: bool) {
    use crate::input::{Key, Mouse, MouseButton};
    use crate::keymap::Keymap;
    use crate::runtime::RuntimeInput;
    use crate::selection::{Hit, Ui};
    use crate::test_support::ui;
    use std::time::{Duration, Instant};

    let mut ui = ui();
    let (keymap, errors) = Keymap::parse(r#"{"select":{"focus_pane":["M"]}}"#);
    assert!(errors.is_empty(), "{errors:?}");
    ui.keymap = keymap;
    ui.popup_size = Some((80, 16));
    let repaint = |ui: &Ui| {
        let (w, h) = ui.popup_size.unwrap();
        ui.terminal_frame(w, h);
        Ok(())
    };
    let press = |ui: &Ui, target: Hit| {
        let hits = ui.mouse.borrow();
        let &(x, y, _, _) = hits.hits.iter().find(|hit| hit.3 == target).unwrap();
        Mouse {
            x,
            y,
            button: MouseButton::Left,
        }
    };
    repaint(&ui).unwrap();
    assert_eq!(ui.key(Key::Mouse(press(&ui, Hit::ModeBadge))), None);
    repaint(&ui).unwrap();
    assert!(ui.mode_menu_open());

    let (tx, rx) = std::sync::mpsc::channel();
    let mut input = RuntimeInput::new(Default::default());
    let size = if resized { (80, 17) } else { (80, 16) };
    if resized {
        assert!(input.resize(&mut ui, &rx, size, None, repaint).unwrap());
        assert!(!ui.mode_menu_open());
    }
    assert!(ui.mode_menu_modal());
    assert_eq!(input.feed(27, &ui), None);
    let deadline = Instant::now() + Duration::from_millis(101);
    assert!(input.escape_timeout_due(deadline, &rx, &ui));
    let key = input.flush(ui.mode_menu_modal());
    assert_eq!(key, Some(Key::Esc));
    input
        .dispatch_key(
            &mut ui,
            &rx,
            key.unwrap(),
            || size,
            |ui, key| {
                assert_eq!(ui.key(key), None);
                repaint(ui)
            },
        )
        .unwrap();
    assert!(!ui.mode_menu_modal());
    assert!(!ui.closed);
    assert!(!input.escape_timeout_due(deadline, &rx, &ui));

    let process = |input: &mut RuntimeInput, ui: &mut Ui, bytes: &[u8]| {
        for &byte in bytes {
            tx.send(Some(byte)).unwrap();
        }
        let mut dispatched = Vec::new();
        let mut focused = Vec::new();
        while let Some(byte) = input
            .pop_buffered()
            .or_else(|| rx.try_recv().ok().flatten())
        {
            let Some(key) = input.feed(byte, ui) else {
                continue;
            };
            if let Key::Mouse(event) = key {
                if input.resize(ui, &rx, size, Some(event), repaint).unwrap() {
                    continue;
                }
            }
            input
                .dispatch_key(
                    ui,
                    &rx,
                    key,
                    || size,
                    |ui, key| {
                        dispatched.push(key);
                        focused.extend(ui.key(key));
                        repaint(ui)
                    },
                )
                .unwrap();
        }
        (dispatched, focused)
    };
    let pane = Hit::Pane("p-b".into());
    let mouse_report = |Mouse { x, y, .. }| format!("\x1b[<0;{};{}M", x + 1, y + 1);
    let original_selection = ui.selected.clone();
    let stale = mouse_report(press(&ui, pane.clone()));
    assert_eq!(process(&mut input, &mut ui, b"["), (vec![], vec![]));
    assert!(!input.escape_timeout_due(Instant::now() + Duration::from_millis(101), &rx, &ui));
    let (dispatched, focused) = process(&mut input, &mut ui, &stale.as_bytes()[2..]);
    assert!(
        dispatched.is_empty() && focused.is_empty() && !ui.closed,
        "late mouse tail dispatched {dispatched:?}, focused {focused:?}, closed={}",
        ui.closed
    );
    assert_eq!(ui.selected, original_selection);

    assert_eq!(
        process(&mut input, &mut ui, b"j"),
        (vec![Key::Char('j')], vec![])
    );
    assert_ne!(ui.selected, original_selection);
    let fresh = press(&ui, pane);
    assert_eq!(
        process(&mut input, &mut ui, mouse_report(fresh).as_bytes()),
        (vec![Key::Mouse(fresh)], vec!["p-b".into()])
    );
    assert!(ui.closed);
}

#[test]
fn modal_escape_fenced_press_survives_minimum_size_bounce() {
    modal_escape_fenced_press_across_minimum_size(FencedReport::AfterMouseMarker);
}

#[test]
fn fenced_csi_before_mouse_marker_survives_escape_deadline() {
    modal_escape_fenced_press_across_minimum_size(FencedReport::BeforeMouseMarker);
}

#[test]
fn fenced_escape_before_csi_survives_escape_deadline() {
    modal_escape_fenced_press_across_minimum_size(FencedReport::AfterEscape);
}

#[test]
fn fenced_escape_before_ss3_survives_minimum_size_bounce_and_deadline() {
    modal_escape_fenced_press_across_minimum_size(FencedReport::BeforeSs3);
}

#[test]
fn fresh_key_resynchronizes_abandoned_fenced_escape_after_deadline() {
    modal_escape_fenced_press_across_minimum_size(FencedReport::AbandonedAfterEscape);
}

#[test]
fn fresh_press_resynchronizes_abandoned_fenced_csi_after_deadline() {
    modal_escape_fenced_press_across_minimum_size(FencedReport::Abandoned);
}

#[test]
fn fresh_quit_resynchronizes_truncated_fenced_mouse_report() {
    use crate::input::Key;
    assert_eq!(
        dispatch_after_mode_menu_fence(b"\x1b[<0;7;", b"q", "{}"),
        (vec![Key::Char('q')], None, true)
    );
}

#[test]
fn fresh_enter_resynchronizes_truncated_fenced_csi_before_mouse_marker() {
    use crate::input::Key;
    assert_eq!(
        dispatch_after_mode_menu_fence(b"\x1b[", b"\r", "{}"),
        (vec![Key::Enter], Some("p-b".into()), true)
    );
}

#[test]
fn late_keyboard_csi_continuation_does_not_dispatch_fenced_key() {
    for tail in [b"A".as_slice(), b"13;1:1u"] {
        assert_eq!(
            dispatch_after_mode_menu_fence(b"\x1b[", tail, "{}"),
            (vec![], None, false)
        );
    }
}

#[test]
fn late_ss3_after_escape_queued_during_kitty_dismissal_does_not_dispatch() {
    use crate::input::Key;
    let keymap = r#"{"select":{"focus_pane":["A","F"]}}"#;
    assert_eq!(
        dispatch_after_mode_menu_fence(b"\x1b", b"OA", keymap),
        (vec![], None, false)
    );
    assert_eq!(
        dispatch_after_mode_menu_fence(b"\x1b", b"OAF", keymap),
        (vec![Key::Char('F')], Some("p-b".into()), true)
    );
}

#[test]
fn late_keyboard_tail_after_timed_out_escape_does_not_dispatch_focus_binding() {
    use crate::input::Key;
    let keymap = r#"{"select":{"focus_pane":["A","F"]}}"#;
    for introducer in [b"[", b"O"] {
        assert_eq!(
            dispatch_after_mode_menu_escape_fence(b"\x1b", introducer, b"A", keymap),
            (vec![], None, false),
            "queued {:?} must fence the late A",
            introducer[0] as char
        );
        assert_eq!(
            dispatch_after_mode_menu_escape_fence(b"\x1b", introducer, b"AF", keymap),
            (vec![Key::Char('F')], Some("p-b".into()), true)
        );
    }
}

#[test]
fn unqueued_csi_tail_after_timed_out_escape_does_not_dispatch_focus_binding() {
    use crate::input::Key;
    let keymap = r#"{"select":{"focus_pane":["A","F"]}}"#;
    for tail in [
        b"[A".as_slice(),
        b"[Z",
        b"[1;5A",
        b"[65u",
        b"[1;6A",
        b"[106;7u",
        b"[106;5:3u",
    ] {
        assert_eq!(
            dispatch_after_mode_menu_escape_fence(b"\x1b", b"", tail, keymap),
            (vec![], None, false),
            "late tail {tail:?} must not reach the table"
        );
        assert_eq!(
            dispatch_after_mode_menu_escape_fence(b"\x1b", b"", &[tail, b"F"].concat(), keymap),
            (vec![Key::Char('F')], Some("p-b".into()), true)
        );
    }
}

#[test]
fn late_kitty_capability_reply_after_timed_out_escape_never_reaches_the_table() {
    use crate::input::Key;
    assert_eq!(
        dispatch_after_mode_menu_escape_fence(b"\x1b", b"", b"[?0u", "{}"),
        (vec![], None, false)
    );
    assert_eq!(
        dispatch_after_mode_menu_escape_fence(b"\x1b", b"", b"[?0u\r", "{}"),
        (vec![Key::Enter], Some("p-b".into()), true)
    );
}

#[test]
fn unrecognized_parameterized_csi_tail_replays_literal_keys_after_timed_out_escape() {
    use crate::input::Key;
    assert_eq!(
        dispatch_after_mode_menu_escape_fence(b"\x1b", b"", b"[1q", "{}"),
        (
            vec![Key::Char('['), Key::Char('1'), Key::Char('q')],
            None,
            true
        )
    );
}

#[test]
fn fresh_o_after_timed_out_escape_dispatches_focus_binding() {
    use crate::input::Key;
    let keymap = r#"{"select":{"focus_pane":["O"]}}"#;
    assert_eq!(
        dispatch_after_mode_menu_escape_fence(b"\x1b", b"", b"O", keymap),
        (vec![Key::Char('O')], Some("p-b".into()), true)
    );
}

#[test]
fn fresh_enter_resynchronizes_truncated_fenced_ss3() {
    use crate::input::Key;
    assert_eq!(
        dispatch_after_mode_menu_fence(b"\x1bO", b"\r", "{}"),
        (vec![Key::Enter], Some("p-b".into()), true)
    );
    assert_eq!(
        dispatch_after_mode_menu_fence(b"\x1bO", b"A\r", "{}"),
        (vec![Key::Enter], Some("p-b".into()), true)
    );
}

#[test]
fn fresh_enter_resynchronizes_truncated_fenced_mouse_report() {
    use crate::input::Key;
    assert_eq!(
        dispatch_after_mode_menu_fence(b"\x1b[<0;7;", b"\r", "{}"),
        (vec![Key::Enter], Some("p-b".into()), true)
    );
}

#[test]
fn late_utf8_continuation_does_not_dispatch_fenced_binding() {
    use crate::input::Key;
    let keymap = r#"{"select":{"focus_pane":["é"]}}"#;
    assert_eq!(
        dispatch_after_mode_menu_fence(b"\xc3", b"\xa9", keymap),
        (vec![], None, false)
    );
    assert_eq!(
        dispatch_after_mode_menu_fence(b"\xc3", b"\xa9\xc3\xa9", keymap),
        (vec![Key::Char('é')], Some("p-b".into()), true)
    );
}

#[test]
fn fresh_ascii_resynchronizes_abandoned_fenced_utf8() {
    use crate::input::Key;
    assert_eq!(
        dispatch_after_mode_menu_fence(b"\xc3", b"q", "{}"),
        (vec![Key::Char('q')], None, true)
    );
}

fn dispatch_after_mode_menu_fence(
    queued: &[u8],
    late: &[u8],
    keymap: &str,
) -> (Vec<crate::input::Key>, Option<String>, bool) {
    dispatch_after_mode_menu_escape_fence(b"\x1b[27u", queued, late, keymap)
}

fn dispatch_after_mode_menu_escape_fence(
    escape: &[u8],
    queued: &[u8],
    late: &[u8],
    keymap: &str,
) -> (Vec<crate::input::Key>, Option<String>, bool) {
    use crate::input::{Key, Mouse, MouseButton};
    use crate::keymap::Keymap;
    use crate::runtime::RuntimeInput;
    use crate::selection::Hit;
    use crate::test_support::ui;
    use std::time::{Duration, Instant};

    let mut ui = ui();
    let (keymap, errors) = Keymap::parse(keymap);
    assert!(errors.is_empty(), "{errors:?}");
    ui.keymap = keymap;
    let size = (80, 16);
    ui.popup_size = Some(size);
    ui.terminal_frame(size.0, size.1);
    let (x, y) = {
        let hits = ui.mouse.borrow();
        let &(x, y, _, _) = hits
            .hits
            .iter()
            .find(|hit| hit.3 == Hit::ModeBadge)
            .unwrap();
        (x, y)
    };
    ui.key(Key::Mouse(Mouse {
        button: MouseButton::Left,
        x,
        y,
    }));
    assert!(ui.mode_menu_modal());

    let (tx, rx) = std::sync::mpsc::channel();
    let mut input = RuntimeInput::new(Default::default());
    let mut key = escape
        .iter()
        .filter_map(|&byte| input.feed(byte, &ui))
        .last();
    if escape == b"\x1b" {
        assert!(input.escape_timeout_due(Instant::now() + Duration::from_millis(101), &rx, &ui));
        key = input.flush(ui.mode_menu_modal());
    }
    assert_eq!(key, Some(Key::Esc));
    input
        .dispatch_key(
            &mut ui,
            &rx,
            key.unwrap(),
            || size,
            |ui, key| {
                assert_eq!(ui.key(key), None);
                ui.terminal_frame(size.0, size.1);
                for &byte in queued {
                    tx.send(Some(byte)).unwrap();
                }
                Ok(())
            },
        )
        .unwrap();
    assert!(!ui.mode_menu_modal());
    assert!(!ui.closed);
    while let Some(byte) = input.pop_buffered() {
        assert_eq!(input.feed(byte, &ui), None);
    }
    assert!(rx.try_recv().is_err());

    let mut dispatched = Vec::new();
    let mut focused = None;
    for &byte in late {
        tx.send(Some(byte)).unwrap();
    }
    while let Some(byte) = input
        .pop_buffered()
        .or_else(|| rx.try_recv().ok().flatten())
    {
        if let Some(key) = input.feed(byte, &ui) {
            input
                .dispatch_key(
                    &mut ui,
                    &rx,
                    key,
                    || size,
                    |ui, key| {
                        dispatched.push(key);
                        focused = ui.key(key);
                        Ok(())
                    },
                )
                .unwrap();
        }
    }
    (dispatched, focused, ui.closed)
}

#[derive(PartialEq)]
enum FencedReport {
    AfterMouseMarker,
    BeforeMouseMarker,
    AfterEscape,
    BeforeSs3,
    AbandonedAfterEscape,
    Abandoned,
}

fn modal_escape_fenced_press_across_minimum_size(fragment: FencedReport) {
    use crate::input::{Key, Mouse, MouseButton};
    use crate::keymap::Keymap;
    use crate::runtime::RuntimeInput;
    use crate::selection::{Hit, Ui};
    use crate::test_support::ui;

    let mut ui = ui();
    let (keymap, errors) = Keymap::parse(r#"{"select":{"focus_pane":["M"]}}"#);
    assert!(errors.is_empty(), "{errors:?}");
    ui.keymap = keymap;
    let usable = (80, 15);
    let undersized = (80, 14);
    let measure_usable = || usable;
    let measure_undersized = || undersized;
    ui.popup_size = Some(usable);
    let repaint = |ui: &Ui| {
        let (w, h) = ui.popup_size.unwrap();
        ui.terminal_frame(w, h);
        Ok(())
    };
    let hit = |ui: &Ui, target: Hit| {
        let hits = ui.mouse.borrow();
        let &(x, y, _, _) = hits.hits.iter().find(|hit| hit.3 == target).unwrap();
        Mouse {
            x,
            y,
            button: MouseButton::Left,
        }
    };
    repaint(&ui).unwrap();
    let pane = hit(&ui, Hit::Pane("p-b".into()));
    assert_eq!(ui.key(Key::Mouse(hit(&ui, Hit::ModeBadge))), None);
    repaint(&ui).unwrap();
    assert!(ui.mode_menu_open());

    let (tx, rx) = std::sync::mpsc::channel();
    let queue = |bytes: &[u8]| {
        for &byte in bytes {
            tx.send(Some(byte)).unwrap();
        }
    };
    let report = format!("\x1b[<0;{};{}M", pane.x + 1, pane.y + 1);
    let split = match fragment {
        FencedReport::AfterMouseMarker => report.rfind(';').unwrap() + 1,
        FencedReport::AfterEscape
        | FencedReport::BeforeSs3
        | FencedReport::AbandonedAfterEscape => 1,
        _ => 2,
    };
    let mut input = RuntimeInput::new(Default::default());
    let escape = b"\x1b[27u"
        .iter()
        .filter_map(|&byte| input.feed(byte, &ui))
        .last();
    assert_eq!(escape, Some(Key::Esc));
    let dismiss = |ui: &mut Ui, key| {
        assert_eq!(ui.key(key), None);
        repaint(ui)?;
        queue(&report.as_bytes()[..split]);
        Ok(())
    };
    input
        .dispatch_key(&mut ui, &rx, escape.unwrap(), measure_undersized, dismiss)
        .unwrap();
    assert!(!ui.mode_menu_modal());
    assert!(!ui.closed);
    assert_eq!(ui.popup_size, Some(undersized));

    assert!(input.resize(&mut ui, &rx, usable, None, repaint).unwrap());
    let process = |input: &mut RuntimeInput, ui: &mut Ui| {
        let mut dispatched = Vec::new();
        let mut focus = None;
        let mut dispatch = |ui: &mut Ui, key| {
            dispatched.push(key);
            if let Some(id) = ui.key(key) {
                focus = Some(id);
            }
            repaint(ui)
        };
        while let Some(byte) = input
            .pop_buffered()
            .or_else(|| rx.try_recv().ok().flatten())
        {
            let Some(key) = input.feed(byte, ui) else {
                continue;
            };
            if let Key::Mouse(event) = key {
                if input.resize(ui, &rx, usable, Some(event), repaint).unwrap() {
                    continue;
                }
            }
            input
                .dispatch_key(ui, &rx, key, measure_usable, &mut dispatch)
                .unwrap();
        }
        (dispatched, focus)
    };
    // Decode whatever survived the bounce before the rest of the report arrives.
    assert_eq!(process(&mut input, &mut ui), (vec![], None));
    let timed_out = if fragment != FencedReport::AfterMouseMarker {
        use std::time::{Duration, Instant};

        assert!(rx.try_recv().is_err());
        let due = input.escape_timeout_due(Instant::now() + Duration::from_millis(101), &rx, &ui);
        if due {
            assert_eq!(input.flush(ui.mode_menu_modal()), None);
        }
        assert!(!ui.mode_menu_modal());
        assert!(!ui.closed);
        due
    } else {
        false
    };
    if fragment == FencedReport::AbandonedAfterEscape {
        // A byte that cannot introduce CSI or SS3 is fresh input.
        queue(b"z");
        assert_eq!(process(&mut input, &mut ui), (vec![Key::Char('z')], None));
    } else if fragment != FencedReport::Abandoned {
        queue(if fragment == FencedReport::BeforeSs3 {
            b"OA"
        } else {
            &report.as_bytes()[split..]
        });
        let (dispatched, focus) = process(&mut input, &mut ui);
        assert_eq!(focus, None, "stale tail focused a pane");
        assert!(
            dispatched.is_empty(),
            "stale tail dispatched {dispatched:?}"
        );
        assert!(!ui.closed);
    }
    assert!(!timed_out, "fenced report is not a standalone Escape");

    let fresh = hit(&ui, Hit::Pane("p-b".into()));
    queue(format!("\x1b[<0;{};{}M", fresh.x + 1, fresh.y + 1).as_bytes());
    let (dispatched, focus) = process(&mut input, &mut ui);
    assert_eq!(dispatched, [Key::Mouse(fresh)]);
    assert_eq!(focus.as_deref(), Some("p-b"));
    assert!(ui.closed);
}

fn mouse_menu_closure_fences_queued_press(option: Option<crate::selection::TableView>) {
    use crate::input::{Key, Mouse, MouseButton};
    use crate::runtime::RuntimeInput;
    use crate::selection::{Hit, TableView, Ui};
    use crate::test_support::ui;

    let size = (80, 16);
    let repaint = |ui: &Ui| {
        ui.terminal_frame(size.0, size.1);
        Ok(())
    };
    let point = |ui: &Ui, target| {
        let hits = ui.mouse.borrow();
        let &(x, y, _, _) = hits.hits.iter().find(|hit| hit.3 == target).unwrap();
        (x, y)
    };
    let mut state = ui();
    state.popup_size = Some(size);
    state.query = "Same".into();
    repaint(&state).unwrap();
    let (x, y) = point(&state, Hit::ModeBadge);
    assert_eq!(
        state.key(Key::Mouse(Mouse {
            x,
            y,
            button: MouseButton::Left,
        })),
        None
    );
    repaint(&state).unwrap();
    assert!(state.mode_menu_open());
    let first = option.map_or_else(
        || point(&state, Hit::Pane("p-a".into())),
        |view| point(&state, Hit::ModeOption(view)),
    );

    // Target a hit in the destination layout, which only becomes active after repaint.
    let expected = option.unwrap_or(TableView::Select);
    let mut destination = ui();
    destination.popup_size = Some(size);
    destination.query = state.query.clone();
    destination.set_table_view(expected);
    repaint(&destination).unwrap();
    let second = point(&destination, Hit::Pane("p-b".into()));
    let (tx, rx) = std::sync::mpsc::channel();
    let queue = |(x, y)| {
        for byte in format!("\x1b[<0;{};{}M", x + 1, y + 1).bytes() {
            tx.send(Some(byte)).unwrap();
        }
    };
    let process = |input: &mut RuntimeInput, ui: &mut Ui| {
        let mut focus = Vec::new();
        while let Some(byte) = input
            .pop_buffered()
            .or_else(|| rx.try_recv().ok().flatten())
        {
            if let Some(key @ Key::Mouse(event)) = input.feed(byte, ui) {
                if !input.resize(ui, &rx, size, Some(event), repaint).unwrap() {
                    input
                        .dispatch_key(
                            ui,
                            &rx,
                            key,
                            || size,
                            |ui, key| {
                                focus.extend(ui.key(key));
                                repaint(ui)
                            },
                        )
                        .unwrap();
                }
            }
        }
        focus
    };
    let mut input = RuntimeInput::new(Default::default());
    queue(first);
    queue(second);
    let focus = process(&mut input, &mut state);
    assert_eq!(state.table_view, expected);
    assert_eq!(state.query, "Same");
    assert!(!state.mode_menu_modal());
    assert!(focus.is_empty(), "queued pane press focused {focus:?}");
    assert!(!state.closed);

    queue(point(&state, Hit::Pane("p-b".into())));
    assert_eq!(process(&mut input, &mut state), ["p-b"]);
    assert!(state.closed);
}

#[test]
fn outside_mode_menu_press_fences_queued_press() {
    mouse_menu_closure_fences_queued_press(None);
}

#[test]
fn current_mode_menu_option_fences_queued_press() {
    mouse_menu_closure_fences_queued_press(Some(crate::selection::TableView::Select));
}

#[test]
fn mode_menu_switch_fences_queued_press_against_repainted_view() {
    mouse_menu_closure_fences_queued_press(Some(crate::selection::TableView::Agent));
}

#[test]
fn escape_across_resize_dismisses_only_the_mode_menu() {
    use crate::input::{Key, Mouse, MouseButton};
    use crate::keymap::Keymap;
    use crate::runtime::RuntimeInput;
    use crate::test_support::ui;

    for (pending_escape, escape_during_redraw, expire_pending_escape, resize_again) in [
        (true, false, false, false),
        (true, false, true, false),
        (false, true, false, false),
        (true, true, false, false),
        (false, true, false, true),
    ] {
        let mut ui = ui();
        let (keymap, errors) = Keymap::parse(r#"{"select":{"focus_pane":["M"]}}"#);
        assert!(errors.is_empty(), "{errors:?}");
        ui.keymap = keymap;
        ui.popup_size = Some((80, 15));
        ui.terminal_frame(80, 15);
        ui.key(Key::Mouse(Mouse {
            x: 77,
            y: 0,
            button: MouseButton::Left,
        }));
        assert!(ui.mode_menu_modal());
        let (tx, rx) = std::sync::mpsc::channel();
        let mut input = RuntimeInput::new(Default::default());
        if pending_escape {
            // This may be a standalone Escape or the prefix of a mouse report.
            assert_eq!(input.feed(27, &ui), None);
        }
        input
            .resize(&mut ui, &rx, (80, 16), None, |ui| {
                ui.terminal_frame(80, 16);
                if escape_during_redraw {
                    tx.send(Some(27)).unwrap();
                }
                Ok(())
            })
            .unwrap();
        if !expire_pending_escape {
            let escape = if escape_during_redraw {
                input.pop_buffered().unwrap()
            } else {
                27
            };
            assert_eq!(input.feed(escape, &ui), None);
        }
        if resize_again {
            input
                .resize(&mut ui, &rx, (80, 14), None, |ui| {
                    ui.terminal_frame(80, 14);
                    Ok(())
                })
                .unwrap();
        }
        let after_deadline = std::time::Instant::now() + std::time::Duration::from_millis(101);
        assert!(ui.mode_menu_modal());
        assert!(!ui.mode_menu_open());
        assert!(input.escape_timeout_due(after_deadline, &rx, &ui));
        let key = input.flush(ui.mode_menu_modal());
        assert_eq!(key, Some(Key::Esc));
        let size = ui.popup_size.unwrap();
        input
            .dispatch_key(
                &mut ui,
                &rx,
                key.unwrap(),
                || size,
                |ui, key| {
                    assert_eq!(ui.key(key), None);
                    ui.terminal_frame(size.0, size.1);
                    Ok(())
                },
            )
            .unwrap();
        assert!(!ui.mode_menu_modal());
        assert!(!ui.closed);
        assert!(!input.escape_timeout_due(after_deadline, &rx, &ui));
        if expire_pending_escape {
            // Only now deliver the tail of the Escape fenced by resize.
            for &byte in b"[<0;1;1M" {
                tx.send(Some(byte)).unwrap();
            }
            let mut dispatched = Vec::new();
            let mut focused = Vec::new();
            while let Some(byte) = input
                .pop_buffered()
                .or_else(|| rx.try_recv().ok().flatten())
            {
                let Some(key) = input.feed(byte, &ui) else {
                    continue;
                };
                if let Key::Mouse(mouse) = key {
                    if input
                        .resize(&mut ui, &rx, size, Some(mouse), |ui| {
                            ui.terminal_frame(size.0, size.1);
                            Ok(())
                        })
                        .unwrap()
                    {
                        continue;
                    }
                }
                input
                    .dispatch_key(
                        &mut ui,
                        &rx,
                        key,
                        || size,
                        |ui, key| {
                            dispatched.push(key);
                            focused.extend(ui.key(key));
                            Ok(())
                        },
                    )
                    .unwrap();
            }
            assert!(focused.is_empty(), "stale mouse tail focused {focused:?}");
            assert!(
                dispatched.is_empty(),
                "stale tail dispatched {dispatched:?}"
            );
            assert!(!ui.closed);
            assert_eq!(input.feed(b'j', &ui), Some(Key::Char('j')));
        }
        assert_eq!(input.flush(ui.mode_menu_modal()), None);
        assert_eq!(input.feed(27, &ui), None);
        let key = input.flush(false);
        assert_eq!(key, Some(Key::Esc));
        input
            .dispatch_key(
                &mut ui,
                &rx,
                key.unwrap(),
                || panic!("regular Escape must not measure the terminal"),
                |ui, key| {
                    assert_eq!(ui.key(key), None);
                    Ok(())
                },
            )
            .unwrap();
        assert!(ui.closed);
    }
}

#[cfg(any(unix, windows))]
#[test]
fn periodic_undersize_keeps_in_flight_modal_dismissal() {
    for split in [4, 1, 0] {
        modal_report_across_resize((80, 14), Some(split), None, Continuation::Usual);
    }
}

#[cfg(any(unix, windows))]
#[test]
fn mouse_detected_resize_marks_reports_queued_behind_a_release() {
    use crate::input::{Mouse, MouseButton};

    modal_report_across_resize(
        (80, 17),
        Some(0),
        Some(Mouse {
            x: 0,
            y: 0,
            button: MouseButton::Release,
        }),
        Continuation::Usual,
    );
}

#[cfg(any(unix, windows))]
#[test]
fn periodic_minimum_crossing_still_discards_non_modal_buffered_input() {
    use crate::input::Key;
    use crate::runtime::RuntimeInput;
    use crate::test_support::ui;

    let mut ui = ui();
    ui.popup_size = Some((80, 15));
    let (tx, rx) = std::sync::mpsc::channel();
    let mut input = RuntimeInput::new(Default::default());
    assert_eq!(input.feed(27, &ui), None);
    tx.send(Some(b'q')).unwrap();
    assert!(input
        .resize(&mut ui, &rx, (80, 14), None, |ui| {
            ui.terminal_frame(80, 14);
            Ok(())
        })
        .unwrap());
    assert!(rx.try_recv().is_err());
    assert_eq!(input.flush(false), None);
    assert!(!ui.closed);
    assert_eq!(input.feed(27, &ui), None);
    assert_eq!(input.flush(false), Some(Key::Esc));
    assert_eq!(ui.key(Key::Esc), None);
    assert!(ui.closed);
}
