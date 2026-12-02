use unicode_general_category::{get_general_category, GeneralCategory};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MouseButton {
    Left,
    Motion,
    Release,
    WheelUp,
    WheelDown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Mouse {
    pub(super) button: MouseButton,
    pub(super) x: usize,
    pub(super) y: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Arrow {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Key {
    Mouse(Mouse),
    Char(char),
    Enter,
    Esc,
    Backspace,
    Up,
    Down,
    Left,
    Right,
    Tab,
    BackTab,
    Ctrl(char),
    Alt(char),
    CtrlArrow(Arrow),
    AltArrow(Arrow),
}

impl Key {
    pub(super) fn parse(text: &str) -> Option<Self> {
        if text.chars().count() == 1 {
            return text
                .chars()
                .next()
                .filter(|c| {
                    *c == ' '
                        || !matches!(
                            get_general_category(*c),
                            GeneralCategory::NonspacingMark
                                | GeneralCategory::SpacingMark
                                | GeneralCategory::EnclosingMark
                                | GeneralCategory::Control
                                | GeneralCategory::Format
                                | GeneralCategory::Surrogate
                                | GeneralCategory::PrivateUse
                                | GeneralCategory::Unassigned
                                | GeneralCategory::SpaceSeparator
                                | GeneralCategory::LineSeparator
                                | GeneralCategory::ParagraphSeparator
                        )
                })
                .map(Self::Char);
        }
        let plain = match text {
            "Enter" => Self::Enter,
            "Esc" => Self::Esc,
            "Backspace" => Self::Backspace,
            "Up" => Self::Up,
            "Down" => Self::Down,
            "Left" => Self::Left,
            "Right" => Self::Right,
            "Tab" => Self::Tab,
            "Shift+Tab" => Self::BackTab,
            "Space" => Self::Char(' '),
            _ => return None,
        };
        Some(plain)
    }
    pub(super) fn label(self) -> String {
        match self {
            Self::Char(' ') => "Space".into(),
            Self::Char(c) => c.to_string(),
            Self::Ctrl(c) => format!("Ctrl+{c}"),
            Self::Alt(c) => format!("Alt+{c}"),
            Self::CtrlArrow(a) => format!("Ctrl+{a:?}"),
            Self::AltArrow(a) => format!("Alt+{a:?}"),
            Self::BackTab => "Shift+Tab".into(),
            other => format!("{other:?}"),
        }
    }

    pub(super) fn is_arrow(self) -> bool {
        matches!(
            self,
            Self::Up
                | Self::Down
                | Self::Left
                | Self::Right
                | Self::CtrlArrow(_)
                | Self::AltArrow(_)
        )
    }

    pub(super) fn display_label(self) -> String {
        let (modifier, arrow) = match self {
            Self::Up => ("", Arrow::Up),
            Self::Down => ("", Arrow::Down),
            Self::Left => ("", Arrow::Left),
            Self::Right => ("", Arrow::Right),
            Self::CtrlArrow(arrow) => ("Ctrl+", arrow),
            Self::AltArrow(arrow) => ("Alt+", arrow),
            Self::Char('/' | '|') => return format!("'{}'", self.label()),
            _ => return self.label(),
        };
        format!(
            "{modifier}{}",
            match arrow {
                Arrow::Up => "↑",
                Arrow::Down => "↓",
                Arrow::Left => "←",
                Arrow::Right => "→",
            }
        )
    }
}

const MAX_SEQUENCE_PREFIX: usize = 128;

fn is_csi_final(byte: u8) -> bool {
    (0x40..=0x7e).contains(&byte)
}

pub(super) struct Keys {
    pub(super) escape: u8,
    utf8: Vec<u8>,
    sequence: Vec<u8>,
    alt: bool,
    discarded: bool,
    pub(super) kitty_response: bool,
    pub(super) escape_started: Option<std::time::Instant>,
}
impl Keys {
    pub(super) fn new() -> Self {
        Self {
            escape: 0,
            utf8: Vec::new(),
            sequence: Vec::new(),
            alt: false,
            discarded: false,
            kitty_response: false,
            escape_started: None,
        }
    }

    pub(super) fn has_pending_input(&self) -> bool {
        self.escape != 0 || !self.utf8.is_empty()
    }

    pub(super) fn can_continue_fenced_input(&self, byte: u8) -> bool {
        match self.escape {
            // CSI and SS3 intermediate, parameter, and final bytes.
            2 | 3 => matches!(byte, 0x20..=0x7e),
            4 => matches!(byte, b'0'..=b'9' | b';' | b'M' | b'm'),
            0 if !self.utf8.is_empty() => {
                let len = self.utf8.len();
                let mut bytes = [0; 4];
                bytes[..len].copy_from_slice(&self.utf8);
                bytes[len] = byte;
                !matches!(std::str::from_utf8(&bytes[..=len]), Err(err) if err.error_len().is_some())
            }
            _ => true,
        }
    }

    // A CSI introducer that might be literal keeps looking ahead until a
    // recognized final or the SGR prefix commits it to the normal parser.
    pub(super) fn probe_csi_tail(&mut self, byte: u8) -> Result<(), Vec<u8>> {
        let plausible = if is_csi_final(byte) {
            self.sequence.push(byte);
            let recognized = std::str::from_utf8(&self.sequence).is_ok_and(|sequence| {
                kitty_capability_response(sequence) == Some(true)
                    || decode_sequence(sequence).is_some()
            });
            self.sequence.pop();
            recognized
        } else {
            self.can_continue_fenced_input(byte) && self.sequence.len() < MAX_SEQUENCE_PREFIX
        };
        if plausible {
            Ok(())
        } else {
            Err(std::mem::take(&mut self.sequence))
        }
    }

    pub(super) fn feed(&mut self, byte: u8) -> Option<Key> {
        if self.escape == 1 {
            if byte == 27 {
                self.escape_started = Some(std::time::Instant::now());
                return Some(Key::Esc);
            }
            self.escape = 0;
            if byte == b'[' || byte == b'O' {
                self.escape = if byte == b'[' { 2 } else { 3 };
                self.sequence.clear();
                return None;
            }
            self.escape_started = None;
            self.alt = true;
        }
        if self.escape >= 2 {
            let mouse =
                self.sequence.first() == Some(&b'<') || (self.discarded && self.escape == 4);
            if mouse && byte == 27 {
                self.sequence.clear();
                self.discarded = false;
                self.escape = 1;
                self.escape_started = Some(std::time::Instant::now());
                return None;
            }
            if !self.discarded {
                self.sequence.push(byte);
            }
            if mouse || self.sequence.first() == Some(&b'<') {
                self.escape = 4;
                self.escape_started = None;
            }
            let complete = if self.escape == 4 {
                matches!(byte, b'M' | b'm')
            } else {
                is_csi_final(byte)
            };
            if !complete {
                if self.sequence.len() > MAX_SEQUENCE_PREFIX {
                    self.discarded = true;
                    self.sequence.clear();
                }
                return None;
            }
            self.escape = 0;
            self.escape_started = None;
            if std::mem::take(&mut self.discarded) {
                return None;
            }
            let sequence = String::from_utf8(std::mem::take(&mut self.sequence)).ok()?;
            if sequence.starts_with('<') {
                return decode_mouse(&sequence).map(Key::Mouse);
            }
            if let Some(valid) = kitty_capability_response(&sequence) {
                self.kitty_response = valid;
                return None;
            }
            return decode_sequence(&sequence).flatten();
        }
        if self.alt && (byte < 0x20 || byte == 127) {
            self.alt = false;
            return None;
        }
        match byte {
            27 => {
                self.escape = 1;
                self.escape_started = Some(std::time::Instant::now());
                None
            }
            b'\r' => Some(Key::Enter),
            b'\t' => Some(Key::Tab),
            127 => {
                self.alt = false;
                Some(Key::Backspace)
            }
            1..=26 => Some(Key::Ctrl((b'a' + byte - 1) as char)),
            _ => {
                self.utf8.push(byte);
                match std::str::from_utf8(&self.utf8) {
                    Ok(s) => {
                        let alt = std::mem::take(&mut self.alt);
                        let c = s.chars().next().and_then(|c| {
                            if alt {
                                c.is_ascii_lowercase().then_some(Key::Alt(c))
                            } else {
                                (!c.is_control()).then_some(Key::Char(c))
                            }
                        });
                        self.utf8.clear();
                        self.alt = false;
                        c
                    }
                    Err(e) if e.error_len().is_none() && self.utf8.len() < 4 => None,
                    Err(_) => {
                        self.utf8.clear();
                        self.alt = false;
                        None
                    }
                }
            }
        }
    }
    pub(super) fn flush(&mut self) -> Option<Key> {
        self.escape_started = None;
        self.discarded = false;
        if self.escape == 1 {
            self.escape = 0;
            Some(Key::Esc)
        } else {
            self.escape = 0;
            self.sequence.clear();
            None
        }
    }
}

fn kitty_capability_response(sequence: &str) -> Option<bool> {
    let flags = sequence.strip_prefix('?')?.strip_suffix('u')?;
    Some(flags.parse::<u32>().is_ok())
}

fn decode_mouse(sequence: &str) -> Option<Mouse> {
    let last = sequence.as_bytes().last()?;
    if !matches!(last, b'M' | b'm') {
        return None;
    }
    let body = &sequence[1..sequence.len() - 1];
    if !body
        .split(';')
        .all(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    let mut fields = body.split(';');
    let button: u8 = fields.next()?.parse().ok()?;
    let x = fields.next()?.parse::<u16>().ok()?.checked_sub(1)? as usize;
    let y = fields.next()?.parse::<u16>().ok()?.checked_sub(1)? as usize;
    if fields.next().is_some() {
        return None;
    }
    let button = match (button, last) {
        (0, b'M') => MouseButton::Left,
        (0, b'm') => MouseButton::Release,
        (35, b'M') => MouseButton::Motion,
        (64, b'M') => MouseButton::WheelUp,
        (65, b'M') => MouseButton::WheelDown,
        _ => return None,
    };
    Some(Mouse { button, x, y })
}

fn arrow_key(arrow: Arrow, modifier: u32) -> Option<Key> {
    match modifier {
        1 => Some(match arrow {
            Arrow::Up => Key::Up,
            Arrow::Down => Key::Down,
            Arrow::Left => Key::Left,
            Arrow::Right => Key::Right,
        }),
        3 => Some(Key::AltArrow(arrow)),
        5 => Some(Key::CtrlArrow(arrow)),
        _ => None,
    }
}

// The outer option says whether the report was recognized; the inner one
// says whether it produces a key under the current input policy.
fn decode_sequence(sequence: &str) -> Option<Option<Key>> {
    let last = sequence.chars().last()?;
    let body = &sequence[..sequence.len() - 1];
    let fields: Vec<_> = body.split(';').collect();
    let modifier = fields
        .get(1)
        .map(|s| s.split(':').next()?.parse::<u32>().ok())
        .unwrap_or(Some(1))?;
    // Kitty releases are not actions; press/repeat are accepted.
    let press_or_repeat = fields
        .get(1)
        .and_then(|s| s.split(':').nth(1))
        .is_none_or(|s| s == "1" || s == "2");
    let recognized = |key: Option<Key>| Some(key.filter(|_| press_or_repeat));
    if let Some(arrow) = match last {
        'A' => Some(Arrow::Up),
        'B' => Some(Arrow::Down),
        'C' => Some(Arrow::Right),
        'D' => Some(Arrow::Left),
        _ => None,
    } {
        if !body.is_empty() && fields[0] != "1" {
            return None;
        }
        return recognized(arrow_key(arrow, modifier));
    }
    if last == 'Z' && body.is_empty() {
        return recognized(Some(Key::BackTab));
    }
    if last != 'u' || fields.len() > 3 {
        return None;
    }
    let code: u32 = fields[0].split(':').next()?.parse().ok()?;
    if let Some(arrow) = match code {
        57350 => Some(Arrow::Left),
        57351 => Some(Arrow::Right),
        57352 => Some(Arrow::Up),
        57353 => Some(Arrow::Down),
        _ => None,
    } {
        return recognized(arrow_key(arrow, modifier));
    }
    let key = match modifier {
        1 => match code {
            13 => Some(Key::Enter),
            27 => Some(Key::Esc),
            127 => Some(Key::Backspace),
            9 => Some(Key::Tab),
            _ => char::from_u32(code)
                .filter(|c| !c.is_control() && code < 57344)
                .map(Key::Char),
        },
        2 if code == 9 => Some(Key::BackTab),
        2 => {
            let shifted = fields[0]
                .split(':')
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(code);
            char::from_u32(shifted)
                .filter(|c| !c.is_control() && shifted < 57344)
                .map(|c| {
                    Key::Char(if shifted == code && c.is_ascii_lowercase() {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    })
                })
        }
        3 | 5 => char::from_u32(code)
            .filter(char::is_ascii_lowercase)
            .map(|c| {
                if modifier == 5 {
                    Key::Ctrl(c)
                } else {
                    Key::Alt(c)
                }
            }),
        _ => None,
    };
    recognized(key)
}
