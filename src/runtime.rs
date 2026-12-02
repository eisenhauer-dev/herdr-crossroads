use std::collections::VecDeque;
use std::io::{self, Read};
use std::path::Path;
use std::sync::mpsc::Receiver;
use std::thread;
use std::time::{Duration, Instant};

use crate::actions::handle_key;
use crate::input::{Key, Keys, Mouse, MouseButton};
use crate::keymap;
use crate::selection::{TableView, Ui};
use crate::status_colors::StatusColors;
use crate::terminal::{draw, terminal_size, Terminal};
use crate::theme;
use crate::topology::snapshot_rows;
#[cfg(any(unix, windows))]
use crate::transport::subscribe;

#[cfg(any(unix, windows))]
pub(crate) mod live_status;
#[cfg(any(unix, windows))]
use live_status::LiveStatus;

const ESCAPE_TIMEOUT: Duration = Duration::from_millis(100);

pub(crate) struct RuntimeInput {
    keys: Keys,
    buffered: VecDeque<u8>,
    stale_bytes: usize,
    stale_input: bool,
    fresh_bracket: bool,
}

impl RuntimeInput {
    pub(crate) fn new(buffered: VecDeque<u8>) -> Self {
        Self {
            keys: Keys::new(),
            buffered,
            stale_bytes: 0,
            stale_input: false,
            fresh_bracket: false,
        }
    }

    pub(crate) fn pop_buffered(&mut self) -> Option<u8> {
        self.buffered.pop_front()
    }

    fn escape_is_protected(&self, ui: &Ui) -> bool {
        self.stale_input || (ui.mode_menu_modal() && !ui.mode_menu_open())
    }

    fn escape_deadline(&self, ui: &Ui) -> Option<Instant> {
        // A fenced prefix outside the menu can't dismiss it. Keep it even
        // before an introducer so a delayed sequence tail cannot become keys.
        if (self.stale_input && !ui.mode_menu_modal())
            || (self.keys.escape > 1 && self.escape_is_protected(ui))
        {
            return None;
        }
        self.keys.escape_started.map(|at| at + ESCAPE_TIMEOUT)
    }

    pub(crate) fn escape_timeout_due(
        &mut self,
        now: Instant,
        input_rx: &Receiver<Option<u8>>,
        ui: &Ui,
    ) -> bool {
        if !self.escape_deadline(ui).is_some_and(|at| now >= at) {
            return false;
        }
        if self.escape_is_protected(ui) {
            // A continuation or another old press may arrive after the resize drain.
            self.buffered.extend(input_rx.try_iter().flatten());
            self.stale_bytes = self.buffered.len();
            return self.buffered.is_empty();
        }
        if ui.mode_menu_modal() {
            if self.buffered.is_empty() {
                if let Some(byte) = input_rx.try_iter().flatten().next() {
                    self.buffered.push_back(byte);
                }
            }
            return self.buffered.is_empty();
        }
        true
    }

    pub(crate) fn feed(&mut self, byte: u8, ui: &Ui) -> Option<Key> {
        let modal = ui.mode_menu_modal();
        let stale_byte = self.stale_bytes > 0;
        // A lone Escape retained after modal timeout has no start time.
        // Queued CSI and SS3 introducers continue the fence. A fresh 'O' is
        // literal; a fresh bracket can still start a delayed CSI tail.
        if !modal
            && self.stale_input
            && self.keys.escape_started.is_none()
            && (self.keys.escape == 1 || self.fresh_bracket)
        {
            match (self.keys.escape, byte) {
                (1, b'[') => self.fresh_bracket = !stale_byte,
                (1, b'O') if stale_byte => {}
                (1, _) => {
                    self.keys = Keys::new();
                    self.stale_input = false;
                }
                (2, _) => match self.keys.probe_csi_tail(byte) {
                    Ok(()) => self.fresh_bracket = !stale_byte,
                    Err(tail) => {
                        self.keys = Keys::new();
                        self.stale_input = false;
                        self.fresh_bracket = false;
                        // Dispatch the literal bracket first, then replay the
                        // lookahead. A repaint fence also protects that prefix.
                        if stale_byte {
                            self.stale_bytes += tail.len();
                        }
                        self.buffered.push_front(byte);
                        for byte in tail.into_iter().rev() {
                            self.buffered.push_front(byte);
                        }
                        return Some(Key::Char('['));
                    }
                },
                _ => {}
            }
        }
        self.stale_bytes = self.stale_bytes.saturating_sub(1);
        let stale_prefix = self.stale_input && self.keys.has_pending_input();
        let resync = if byte == 27 {
            // In either menu state, a new Escape starts a frame after CSI/SS3.
            stale_prefix || (modal && matches!(self.keys.escape, 2 | 3))
        } else {
            stale_prefix
                && !stale_byte
                && ((!modal && self.keys.escape == 1 && !matches!(byte, b'[' | b'O'))
                    || !self.keys.can_continue_fenced_input(byte))
        };
        if resync {
            // A new Escape starts a new frame. Reprocess unfenced bytes
            // that cannot continue the old input instead of swallowing them.
            self.keys = Keys::new();
        }
        let stale = stale_byte || (stale_prefix && !resync);
        let key = self.keys.feed(byte);
        self.fresh_bracket &= self.keys.escape == 2;
        // Keep the stale marker until resize inspects a decoded mouse report.
        self.stale_input = match self.keys.escape {
            1 => stale_byte,
            _ => stale && (self.keys.has_pending_input() || matches!(key, Some(Key::Mouse(_)))),
        };
        key.filter(|key| !stale || matches!(key, Key::Mouse(_)) || (modal && *key == Key::Esc))
    }

    pub(crate) fn flush(&mut self, modal: bool) -> Option<Key> {
        if modal && self.stale_bytes == 0 && self.keys.escape == 1 {
            // Dismiss once without dropping a prefix that may have a late tail.
            self.stale_input = true;
            return self.keys.escape_started.take().map(|_| Key::Esc);
        }
        let key = self.keys.flush();
        self.fresh_bracket = false;
        let stale = self.stale_input;
        self.stale_input = stale && self.keys.has_pending_input();
        key.filter(|_| !stale)
    }

    pub(crate) fn dispatch_key(
        &mut self,
        ui: &mut Ui,
        input_rx: &Receiver<Option<u8>>,
        key: Key,
        measure_size: impl FnOnce() -> (usize, usize),
        dispatch: impl FnOnce(&mut Ui, Key) -> io::Result<()>,
    ) -> io::Result<()> {
        let was_modal = ui.mode_menu_modal();
        if was_modal && key == Key::Esc {
            // Escape can beat the periodic size poll. Dismiss and repaint at the
            // actual size.
            ui.popup_size = ui.popup_size.map(|_| measure_size());
        }
        dispatch(ui, key)?;
        if was_modal && !ui.mode_menu_modal() {
            self.fence_queued_input(input_rx);
        }
        Ok(())
    }

    fn fence_queued_input(&mut self, input_rx: &Receiver<Option<u8>>) {
        // Carry input already started or queued through the repaint without
        // letting old mouse coordinates or keys reach the underlying view.
        self.stale_input = self.keys.has_pending_input();
        self.buffered.extend(input_rx.try_iter().flatten());
        self.stale_bytes = self.buffered.len();
    }

    pub(crate) fn resize(
        &mut self,
        ui: &mut Ui,
        input_rx: &Receiver<Option<u8>>,
        size: (usize, usize),
        event: Option<Mouse>,
        redraw: impl FnOnce(&Ui) -> io::Result<()>,
    ) -> io::Result<bool> {
        let resized = ui.popup_size != Some(size);
        let modal = ui.mode_menu_modal();
        let left = event.is_some_and(|event| event.button == MouseButton::Left);
        let dismiss_invalidated_menu = modal && !ui.mode_menu_open() && left;
        if !(resized || event.is_some() && self.stale_input || dismiss_invalidated_menu) {
            return Ok(false);
        }
        let crosses_minimum = event.is_none()
            && (ui.popup_size.is_some_and(|(w, h)| w < 80 || h < 15)
                != (size.0 < 80 || size.1 < 15));
        // Fenced input can still be buffered before its first byte reaches the decoder.
        let preserve_fenced_input = modal
            || (crosses_minimum
                && (self.stale_bytes > 0 || (self.stale_input && self.keys.has_pending_input())));
        if crosses_minimum && !preserve_fenced_input {
            // Do not apply buffered keys from the previous popup mode after resizing.
            self.keys = Keys::new();
            self.stale_input = false;
            while input_rx.try_recv().is_ok() {}
        }
        ui.popup_size = Some(size);
        if modal && left {
            ui.close_mode_menu();
        }
        if !resized && !modal {
            return Ok(true);
        }
        redraw(ui)?;
        if (resized && preserve_fenced_input) || (modal && !ui.mode_menu_modal()) {
            self.fence_queued_input(input_rx);
        }
        Ok(true)
    }
}

pub(crate) fn run(table_view: TableView) -> io::Result<()> {
    let config_dir = std::env::var_os("HERDR_PLUGIN_CONFIG_DIR").filter(|dir| !dir.is_empty());
    let (keymap, keymap_errors) = keymap::Keymap::load(config_dir.as_deref().map(Path::new));
    let (status_colors, status_errors) =
        StatusColors::load_diagnostics(config_dir.as_deref().map(Path::new));
    let (theme_index, theme_diagnostics) =
        theme::load_diagnostics(config_dir.as_deref().map(Path::new));
    let executable = std::env::var_os("HERDR_BIN_PATH")
        .filter(|path| !path.is_empty())
        .unwrap_or_else(|| "herdr".into());
    let width = terminal_size().1;
    let mut terminal = Terminal::enter()?;
    let (input_tx, input_rx) = std::sync::mpsc::channel();
    let raw_terminal = terminal.0.is_some();
    let dispatch = |ui: &mut Ui, key| handle_key(ui, key, raw_terminal);
    let measure_size = || {
        let (height, width) = terminal_size();
        (width, height)
    };
    thread::spawn(move || {
        let mut input = io::stdin().lock();
        let mut byte = [0];
        loop {
            match input.read(&mut byte) {
                Ok(0) => {
                    if input_tx.send(None).is_err() || !raw_terminal {
                        break;
                    }
                }
                Ok(_) => {
                    if input_tx.send(Some(byte[0])).is_err() {
                        break;
                    }
                }
                Err(_) => {
                    let _ = input_tx.send(None);
                    break;
                }
            }
        }
    });
    let mut keys = Keys::new();
    let mut buffered = VecDeque::new();
    terminal.query()?;
    if terminal.0.is_some() {
        let deadline = Instant::now() + Duration::from_millis(100);
        let mut probe = Vec::new();
        while Instant::now() < deadline && !keys.kitty_response {
            match input_rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(Some(byte)) => {
                    probe.push(byte);
                    keys.feed(byte);
                    if keys.kitty_response {
                        // Only the response is consumed; preceding user input is preserved.
                        if let Some(at) = probe.windows(3).rposition(|w| w == b"\x1b[?") {
                            buffered.extend(probe.drain(..at));
                        }
                        probe.clear();
                    }
                }
                Ok(None) => {}
                Err(_) => break,
            }
        }
        buffered.extend(probe);
    }
    if keys.kitty_response {
        terminal.enable_kitty()?;
    }
    if keymap.mouse_enabled {
        terminal.enable_mouse()?;
    }
    let mut input = RuntimeInput::new(buffered);
    #[cfg(any(unix, windows))]
    let live_status_enabled =
        std::env::var_os("HERDR_SOCKET_PATH").is_some_and(|path| !path.is_empty());
    #[cfg(any(unix, windows))]
    let mut status = if live_status_enabled && keymap_errors.is_empty() && status_errors.is_empty()
    {
        subscribe(&executable, false).ok()
    } else {
        None
    };
    let mut ui = Ui::new(if keymap_errors.is_empty() && status_errors.is_empty() {
        snapshot_rows(&executable, width, false)?
    } else {
        Vec::new()
    });
    if let Some(row) = std::env::var("HERDR_PLUGIN_CONTEXT_JSON")
        .ok()
        .and_then(|context| serde_json::from_str::<serde_json::Value>(&context).ok())
        .and_then(|context| {
            ui.rows
                .iter()
                .find(|row| Some(row.id.as_str()) == context["focused_pane_id"].as_str())
        })
    {
        ui.selected = Some(row.id.clone());
    }
    ui.set_table_view(table_view);
    ui.keymap = keymap;
    ui.keymap_errors = keymap_errors;
    ui.status_colors = status_colors;
    ui.status_errors = status_errors;
    ui.theme_index = theme_index;
    ui.theme_invalid = !theme_diagnostics.is_empty();
    ui.theme_error = ui.theme_invalid.then(|| {
        format!(
            "Theme configuration: {}; using Mocha",
            theme_diagnostics.messages().join("; ")
        )
    });
    ui.theme_diagnostics = theme_diagnostics;
    if ui.theme_invalid || ui.theme_index != 0 {
        ui.auto_toast = None;
    }
    ui.config_dir = config_dir.map(Into::into);
    ui.width = width;
    if terminal.0.is_some() {
        let (height, width) = terminal_size();
        ui.popup_size = Some((width, height));
    }
    #[cfg(any(unix, windows))]
    live_status::bootstrap(&mut status, &mut ui);
    draw(&ui, terminal.0.is_some())?;
    let mut next_hint = Instant::now() + Duration::from_secs(2);
    #[cfg(any(unix, windows))]
    let mut next_size_check = Instant::now() + Duration::from_millis(250);
    #[cfg(any(unix, windows))]
    let mut live_status = LiveStatus::new(live_status_enabled, status);
    loop {
        let hint_due = ui.hint_more.get() && terminal.0.is_some() && Instant::now() >= next_hint;
        if input.escape_timeout_due(Instant::now(), &input_rx, &ui) {
            if let Some(key) = input.flush(ui.mode_menu_modal()) {
                input.dispatch_key(&mut ui, &input_rx, key, measure_size, dispatch)?;
            }
            if ui.closed {
                break;
            }
        }
        #[cfg(any(unix, windows))]
        if terminal.0.is_some() && (Instant::now() >= next_size_check || hint_due) {
            let (height, width) = terminal_size();
            input.resize(&mut ui, &input_rx, (width, height), None, |ui| {
                draw(ui, true)
            })?;
            next_size_check = Instant::now() + Duration::from_millis(250);
        }
        if hint_due {
            ui.hint_scroll.set(ui.hint_scroll.get().wrapping_add(1));
            draw(&ui, true)?;
            next_hint = Instant::now() + Duration::from_secs(2);
        }
        #[cfg(any(unix, windows))]
        live_status.poll(&mut ui, terminal.0.is_some(), &executable, width)?;
        let wait = input
            .escape_deadline(&ui)
            .map(|at| {
                at.saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(50))
            })
            .unwrap_or(Duration::from_millis(50));
        let incoming = if let Some(byte) = input.pop_buffered() {
            Ok(Some(byte))
        } else {
            input_rx.recv_timeout(wait)
        };
        let byte = match incoming {
            Ok(Some(byte)) => byte,
            Ok(None) => {
                if !raw_terminal {
                    if let Some(key) = input.flush(ui.mode_menu_modal()) {
                        input.dispatch_key(&mut ui, &input_rx, key, measure_size, dispatch)?;
                    }
                }
                if terminal.0.is_none() || ui.closed {
                    break;
                }
                continue;
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
        };
        if let Some(key) = input.feed(byte, &ui) {
            if let (Key::Mouse(event), true) = (key, terminal.0.is_some()) {
                let (height, width) = terminal_size();
                if input.resize(&mut ui, &input_rx, (width, height), Some(event), |ui| {
                    draw(ui, true)
                })? {
                    continue;
                }
            }
            input.dispatch_key(&mut ui, &input_rx, key, measure_size, dispatch)?;
            if ui.closed {
                break;
            }
        }
    }
    Ok(())
}
