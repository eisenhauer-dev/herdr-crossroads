use ratatui::buffer::CellWidth;
use ratatui::{
    style::{Color, Style},
    text::Span,
};

use super::{clipped, columns, sgr_bg, sgr_fg, wrapped};
use crate::input::Key;
use crate::keymap::{Action, Context};
use crate::selection::{Hit, Mode, TableView, Ui};

type HintPart = (String, Option<Hit>);

fn contrast_text(r: u8, g: u8, b: u8) -> Color {
    let [r, g, b] = [r, g, b].map(|channel| {
        let channel = f64::from(channel) / 255.0;
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    });
    let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    // Choose whichever yields the higher WCAG contrast ratio against the fill.
    let value = if (luminance + 0.05) / 0.05 >= 1.05 / (luminance + 0.05) {
        0
    } else {
        255
    };
    Color::Rgb(value, value, value)
}

// Preserve the styled cells left of the overlay (layout lines contain only SGR).
fn overlay_prefix(line: &str, end: usize) -> String {
    let mut prefix = String::new();
    let mut used = 0;
    'runs: for (i, run) in line.split('\x1b').enumerate() {
        let text = if i == 0 {
            run
        } else {
            let (sgr, text) = run.split_once('m').expect("layout emits only SGR");
            prefix.push('\x1b');
            prefix.push_str(sgr);
            prefix.push('m');
            text
        };
        for grapheme in Span::raw(text).styled_graphemes(Style::default()) {
            let cells = grapheme.symbol.cell_width() as usize;
            if used + cells > end {
                break 'runs;
            }
            used += cells;
            prefix.push_str(grapheme.symbol);
        }
    }
    prefix.push_str(&" ".repeat(end - used));
    prefix
}

impl Ui {
    pub(crate) fn search_prompt_geometry(&self, width: usize) -> (String, usize) {
        let badge = match if self.mode == Mode::Search {
            self.search_return
        } else {
            self.mode
        } {
            Mode::Select | Mode::Search => match self.table_view {
                TableView::Select => "MODE: PANES",
                TableView::Agent => "MODE: AGENTS",
            },
            Mode::Help => "MODE: HELP",
            Mode::Themes => "MODE: THEMES",
        };
        let mut badge = if badge == "MODE: AGENTS" {
            format!("{badge} [{}]", self.agent_status_filter.unwrap_or("all"))
        } else {
            badge.to_owned()
        };
        if self.mode_badge_enabled() {
            badge.push_str(" ▾");
        }
        let available = width.saturating_sub(4 + badge.cell_width() as usize + 1);
        (badge, available)
    }

    pub(super) fn mode_badge_and_menu(&self, lines: &mut [String], width: usize) {
        if !self.mode_badge_enabled() {
            return;
        }
        let (badge, available) = self.search_prompt_geometry(width);
        self.hit(
            3 + available,
            0,
            badge.cell_width() as usize,
            Hit::ModeBadge,
        );
        if lines.len() < 3 || !self.mode_menu_modal() {
            return;
        }
        if !self.mode_menu_open() {
            let hint = " Click or Esc: dismiss mode menu ";
            let left = width - 2 - hint.len();
            lines[1] = format!("{}\x1b[7m{hint}\x1b[0m", overlay_prefix(&lines[1], left));
            return;
        }
        let menu_width = 12;
        let left = width - 2 - menu_width;
        let theme = self.theme();
        for (option, (view, label)) in [(TableView::Select, "Panes"), (TableView::Agent, "Agents")]
            .into_iter()
            .enumerate()
        {
            let y = option + 1;
            let check = if self.table_view == view { "✓" } else { " " };
            let text = format!(" {check} {label}");
            let padding = " ".repeat(menu_width - text.cell_width() as usize);
            lines[y] = format!(
                "{}\x1b[0m{}{}\x1b[7m{text}{padding}\x1b[0m",
                overlay_prefix(&lines[y], left),
                if theme.background == Color::Reset {
                    String::new()
                } else {
                    sgr_bg(theme.background)
                },
                sgr_fg(theme.text)
            );
            self.hit(left, y, menu_width, Hit::ModeOption(view));
        }
    }

    pub(crate) fn search_text(&self, query: &str, width: usize) -> String {
        let (_, available) = self.search_prompt_geometry(width);
        let label = clipped("Search: ", available.saturating_sub(1));
        let budget = available.saturating_sub(label.cell_width() as usize + 1);
        let source = Span::raw(query);
        let graphemes: Vec<_> = source.styled_graphemes(Style::default()).collect();
        let mut start = query.len();
        let mut used = 0;
        for grapheme in graphemes.iter().rev() {
            let cells = grapheme.symbol.cell_width() as usize;
            if used + cells > budget {
                break;
            }
            used += cells;
            start -= grapheme.symbol.len();
        }
        format!("{label}{}", &query[start..])
    }

    pub(super) fn search_prompt(
        &self,
        context: Context,
        query: &str,
        searching: bool,
        width: usize,
        ansi: bool,
    ) -> String {
        let (badge, available) = self.search_prompt_geometry(width);
        let text = if !query.is_empty() || searching {
            self.search_text(query, width)
        } else {
            let text = format!(
                "Search: {} to search",
                self.keymap.display_labels(context, "open_search")
            );
            let pages = wrapped(&text, available);
            if pages.len() > 1 {
                self.hint_more.set(true);
            }
            clipped(&pages[self.hint_scroll.get() % pages.len()], available)
        };
        let padding = " ".repeat(available.saturating_sub(text.cell_width() as usize) + 1);
        if !ansi {
            return format!("{text}{padding}{badge}");
        }
        if let Some(status) = self
            .agent_status_filter
            .filter(|_| badge.starts_with("MODE: AGENTS"))
        {
            let theme = self.theme();
            let color = self.status_colors.themed(status, theme);
            let reset_text = sgr_fg(theme.text);
            if let Color::Rgb(r, g, b) = color {
                let fill = sgr_bg(color);
                let ink = sgr_fg(contrast_text(r, g, b));
                let reset_bg = if theme.background == Color::Reset {
                    "\x1b[49m".to_owned()
                } else {
                    sgr_bg(theme.background)
                };
                format!("{text}{padding}{fill}{ink}{badge}{reset_text}{reset_bg}")
            } else {
                let color = sgr_fg(color);
                format!("{text}{padding}{color}\x1b[7m{badge}\x1b[27m{reset_text}")
            }
        } else {
            format!("{text}{padding}\x1b[7m{badge}\x1b[27m")
        }
    }

    fn hint_lines(&self, context: Context, width: usize) -> Vec<Vec<HintPart>> {
        let actions: &[(Hit, &str)] = match context {
            Context::Select | Context::Agent => &[
                (Hit::Action(Action::NextRow), "↓pane"),
                (Hit::Action(Action::PreviousRow), "↑pane"),
                (Hit::Action(Action::PreviousTab), "↑tab"),
                (Hit::Action(Action::NextTab), "↓tab"),
                (Hit::Action(Action::NextWorkspace), "↓ws"),
                (Hit::Action(Action::PreviousWorkspace), "↑ws"),
                (Hit::Action(Action::FocusPane), "focus"),
                (Hit::Action(Action::Close), "exit"),
                (Hit::Action(Action::OpenHelp), "keys"),
                if context == Context::Agent {
                    (Hit::Action(Action::OpenSelect), "panes")
                } else {
                    (Hit::Action(Action::OpenAgent), "agents")
                },
            ],
            Context::Help => &[
                (Hit::Action(Action::NextCategory), "↓move"),
                (Hit::Action(Action::PreviousCategory), "↑move"),
                (Hit::Key(Key::Enter), "run"),
                (Hit::Action(Action::Close), "close keys"),
            ],
            Context::Themes => &[
                (Hit::Action(Action::NextTheme), "↓theme"),
                (Hit::Action(Action::PreviousTheme), "↑theme"),
                (
                    Hit::Action(Action::TogglePreview),
                    if self.theme_table_preview {
                        "back to list"
                    } else {
                        "preview"
                    },
                ),
                (Hit::Action(Action::Save), "save"),
                (Hit::Action(Action::Cancel), "cancel"),
            ],
        };
        let units = actions.iter().filter_map(|(hit, meaning)| {
            let keys = match hit {
                Hit::Action(action) => self.keymap.footer_labels(context, action.name()),
                Hit::Key(Key::Enter) => "Enter".to_owned(),
                _ => unreachable!(),
            };
            (!keys.is_empty()).then(|| vec![(format!("{keys}: {meaning}"), Some(hit.clone()))])
        });
        let filters = (context == Context::Agent).then(|| {
            let mut group = Vec::new();
            for action in [
                Action::FilterBlocked,
                Action::FilterIdle,
                Action::FilterDone,
                Action::FilterWorking,
                Action::FilterUnknown,
                Action::FilterAll,
            ] {
                let binding = self
                    .keymap
                    .bindings
                    .iter()
                    .find(|b| b.context == context && b.action == action)
                    .unwrap();
                for key in &binding.keys {
                    if !group.is_empty() {
                        group.push(("/".to_owned(), None));
                    }
                    group.push((key.display_label(), Some(Hit::Action(action))));
                }
            }
            group.push((": Filter".to_owned(), None));
            group
        });
        let mut lines: Vec<Vec<HintPart>> = Vec::new();
        let mut used = 0;
        for unit in units.chain(filters) {
            let size = unit.iter().map(|(text, _)| columns(text)).sum::<usize>();
            if used > 0 && used + columns(" · ") + size <= width.saturating_sub(4) {
                let line = lines.last_mut().unwrap();
                line.push((" · ".to_owned(), None));
                line.extend(unit);
                used += columns(" · ") + size;
            } else {
                lines.push(unit);
                used = size;
            }
        }
        lines
    }

    pub(crate) fn hint_rows(&self, context: Context, width: usize, height: usize) -> usize {
        let minimum = if context == Context::Themes { 2 } else { 1 };
        let table_minimum = if height <= 6 {
            3
        } else {
            5 + usize::from(width >= 110 && height >= 8)
        };
        let minimum_body = match context {
            Context::Select | Context::Agent => table_minimum,
            Context::Help => 4,
            Context::Themes if self.theme_table_preview => table_minimum + 1,
            Context::Themes => 2,
        };
        self.hint_lines(context, width)
            .len()
            .max(minimum)
            .min(3)
            .min(
                height
                    .saturating_sub(minimum_body + usize::from(self.theme_notice().is_some()))
                    .max(1),
            )
    }

    #[cfg(test)]
    pub(crate) fn hints(
        &self,
        context: Context,
        width: usize,
        budget: usize,
        ansi: bool,
    ) -> Vec<String> {
        self.hints_at(context, width, budget, ansi, 0)
    }

    pub(crate) fn hints_at(
        &self,
        context: Context,
        width: usize,
        budget: usize,
        ansi: bool,
        y: usize,
    ) -> Vec<String> {
        let lines = self.hint_lines(context, width);
        let budget = budget.max(1);
        let pages = lines.len().div_ceil(budget);
        if ansi && pages > 1 {
            self.hint_more.set(true);
        }
        let start = if ansi {
            (self.hint_scroll.get() % pages) * budget
        } else {
            0
        };
        let mut result: Vec<_> = lines
            .into_iter()
            .skip(start)
            .take(if ansi { budget } else { usize::MAX })
            .enumerate()
            .map(|(row, units)| {
                let mut line = String::from("  ");
                let mut x = 2;
                for (part, hit) in units {
                    let width = part.cell_width() as usize;
                    if let Some(hit) = hit {
                        self.hit(x, y + row, width, hit);
                    }
                    line.push_str(&part);
                    x += width;
                }
                line
            })
            .collect();
        if ansi {
            result.resize(budget, String::new());
        }
        result
    }

    pub(super) fn search_edit_hits(&self, y: usize, text: &str) {
        use crate::input::Key;
        let erase = text.find("Backspace").unwrap();
        let return_label = text[..erase].trim_end_matches([' ', '·']);
        self.hit(
            2,
            y,
            return_label.cell_width() as usize,
            Hit::Key(Key::Enter),
        );
        let x = 2 + text[..erase].cell_width() as usize;
        self.hit(
            x,
            y,
            "Backspace: erase".cell_width() as usize,
            Hit::Key(Key::Backspace),
        );
    }
}
