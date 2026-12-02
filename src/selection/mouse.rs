use crate::input::{Key, Mouse, MouseButton};
use crate::keymap::Action;

use super::{Mode, TableView, Ui};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Hit {
    Pane(String),
    Theme(usize),
    Help(usize),
    Action(Action),
    Search,
    Key(Key),
    ModeBadge,
    ModeOption(TableView),
}

#[derive(Default)]
pub(crate) struct MouseState {
    pub(crate) hits: Vec<(usize, usize, usize, Hit)>,
    pub(crate) signature: String,
    pub(crate) scroll_max: usize,
    pub(crate) last_motion: Option<(usize, usize)>,
    pub(crate) hovered_pane: Option<((usize, usize), String)>,
    layout_size: Option<(usize, usize)>,
    mode_menu: ModeMenu,
}

#[derive(Default, PartialEq, Eq)]
enum ModeMenu {
    #[default]
    Closed,
    Open,
    DismissOnly,
}

impl Ui {
    pub(crate) fn mode_badge_enabled(&self) -> bool {
        self.mode == Mode::Select
            && self.keymap.mouse_enabled
            && self.popup_size.is_some_and(|(w, h)| w >= 80 && h >= 15)
            && !self.configuration_failed()
    }

    pub(crate) fn mode_menu_open(&self) -> bool {
        self.mode_badge_enabled() && self.mouse.borrow().mode_menu == ModeMenu::Open
    }

    pub(crate) fn mode_menu_modal(&self) -> bool {
        self.mouse.borrow().mode_menu != ModeMenu::Closed
    }

    pub(crate) fn close_mode_menu(&self) {
        let mut mouse = self.mouse.borrow_mut();
        mouse.mode_menu = ModeMenu::Closed;
        mouse.hits.clear();
    }

    pub(super) fn mode_menu_key(&self, key: Key) -> bool {
        if !self.mode_menu_modal() {
            return false;
        }
        if key == Key::Esc {
            self.close_mode_menu();
        }
        true
    }

    fn mouse_signature(&self) -> String {
        format!(
            "{:?}:{:?}:{:?}:{:?}:{:?}:{:?}:{:?}:{}:{}:{}:{:?}:{}:{}:{:?}:{:?}",
            self.mode,
            self.table_view,
            self.agent_status_filter,
            self.selected,
            self.query,
            self.help.selected,
            self.help.query,
            self.help.searching,
            self.theme_cursor,
            self.theme_table_preview,
            self.popup_size,
            self.hint_scroll.get(),
            self.keymap.mouse_enabled,
            self.rows
                .iter()
                .map(|r| (
                    &r.id,
                    &r.workspace_id,
                    &r.tab_id,
                    &r.status,
                    &r.workspace,
                    &r.tab,
                    &r.pane,
                    &r.agent,
                    &r.agent_metadata,
                    &r.worktree_source,
                    r.linked_worktree,
                ))
                .collect::<Vec<_>>(),
            (
                self.viewport_start.get(),
                self.help.viewport_start.get(),
                self.theme_viewport_start.get()
            )
        )
    }

    pub(crate) fn begin_mouse_layout(&self) {
        let mut mouse = self.mouse.borrow_mut();
        if mouse.layout_size != self.popup_size {
            // The terminal can deliver a pre-resize press even after repaint.
            if mouse.mode_menu == ModeMenu::Open {
                mouse.mode_menu = ModeMenu::DismissOnly;
            }
            mouse.hovered_pane = None;
            mouse.layout_size = self.popup_size;
        }
        mouse.hits.clear();
        mouse.scroll_max = 0;
    }

    pub(crate) fn finish_mouse_layout(&self) {
        let mut mouse = self.mouse.borrow_mut();
        mouse.signature = self.mouse_signature();
    }

    pub(crate) fn hit(&self, x: usize, y: usize, width: usize, target: Hit) {
        if width > 0 {
            self.mouse.borrow_mut().hits.push((x, y, width, target));
        }
    }

    pub(super) fn action(&mut self, action: Action) -> Option<String> {
        self.follow_selection = true;
        self.theme_error = None;
        self.auto_toast = None;
        match self.mode {
            Mode::Select => self.select_action(action, &self.visible()),
            Mode::Help => self.help_action(action),
            Mode::Themes => self.themes_action(action),
            Mode::Search => None,
        }
    }

    pub(crate) fn mouse_input(&mut self, event: Mouse) -> Option<String> {
        if self.mode_menu_modal() {
            if event.button == MouseButton::Left {
                let option = match (self.mode_menu_open() && self.mouse_layout_current())
                    .then(|| self.hit_at(event))
                    .flatten()
                {
                    Some(Hit::ModeOption(view)) => Some(view),
                    _ => None,
                };
                self.close_mode_menu();
                if let Some(view) = option.filter(|view| *view != self.table_view) {
                    return self.action(match view {
                        TableView::Select => Action::OpenSelect,
                        TableView::Agent => Action::OpenAgent,
                    });
                }
            }
            return None;
        }
        if !self.keymap.mouse_enabled {
            return None;
        }
        let (width, height) = self.popup_size?;
        if event.x >= width || event.y >= height {
            return None;
        }
        if event.button == MouseButton::Release {
            return None;
        }
        if !self.mouse_layout_current() {
            return None;
        }
        let agent_cards = self.table_view == super::TableView::Agent
            && (matches!(self.mode, Mode::Select | Mode::Search)
                || (self.mode == Mode::Themes && self.theme_table_preview));
        if agent_cards && event.button == MouseButton::Motion {
            let mut mouse = self.mouse.borrow_mut();
            if mouse.last_motion == Some((event.x, event.y)) {
                return None;
            }
            mouse.last_motion = Some((event.x, event.y));
        }
        if matches!(event.button, MouseButton::WheelUp | MouseButton::WheelDown) {
            self.mouse.borrow_mut().hovered_pane = None;
            if agent_cards {
                self.mouse.borrow_mut().last_motion = Some((event.x, event.y));
            }
            let down = event.button == MouseButton::WheelDown;
            if self.configuration_failed() || width < 80 || height < 15 {
                return self.keyboard(if down { Key::Down } else { Key::Up });
            }
            let start = if self.mode == Mode::Help {
                &self.help.viewport_start
            } else if self.mode == Mode::Themes && !self.theme_table_preview {
                &self.theme_viewport_start
            } else {
                &self.viewport_start
            };
            let max = self.mouse.borrow().scroll_max;
            start.set(if down {
                start.get().saturating_add(1).min(max)
            } else {
                start.get().saturating_sub(1).min(max)
            });
            self.follow_selection = false;
            return None;
        }
        let target = self.hit_at(event);
        let point = (event.x, event.y);
        {
            let mut mouse = self.mouse.borrow_mut();
            if let Some((at, id)) = &mouse.hovered_pane {
                if *at != point {
                    mouse.hovered_pane = None;
                } else if event.button == MouseButton::Motion
                    || !matches!(&target, Some(Hit::Pane(pane)) if pane == id)
                {
                    // A hover can reflow rows under a stationary pointer.
                    return None;
                }
            }
        }
        let target = target?;
        let activate = event.button == MouseButton::Left;
        let result = match &target {
            Hit::Pane(id) => {
                let visible = self.visible();
                let &next = visible.iter().find(|&&i| self.rows[i].id == *id)?;
                let current = self.selected_index(&visible);
                let reflow = !agent_cards
                    && Some(next) != current
                    && (self.rows[next].agent_metadata.branch.is_some()
                        || current.is_some_and(|i| self.rows[i].agent_metadata.branch.is_some()));
                self.theme_error = None;
                self.auto_toast = None;
                self.selected = Some(id.clone());
                if agent_cards || reflow {
                    self.follow_selection = true;
                }
                if activate {
                    self.mode = Mode::Select;
                    self.action(Action::FocusPane)
                } else if reflow {
                    let mut mouse = self.mouse.borrow_mut();
                    mouse.hovered_pane = Some((point, id.clone()));
                    mouse.hits.clear();
                    return None;
                } else {
                    None
                }
            }
            Hit::ModeBadge if activate => {
                let mut mouse = self.mouse.borrow_mut();
                mouse.mode_menu = ModeMenu::Open;
                mouse.hits.clear();
                return None;
            }
            Hit::Theme(index) => {
                let previous = self.theme_cursor;
                self.theme_error = None;
                self.auto_toast = None;
                self.theme_cursor = *index;
                self.theme_cursor_changed(previous);
                if activate {
                    self.action(Action::Save)
                } else {
                    None
                }
            }
            Hit::Help(index) => {
                self.help.selected = Some(*index);
                if activate {
                    self.activate_help()
                } else {
                    None
                }
            }
            Hit::Action(action) if activate => self.action(*action),
            Hit::Key(key) if activate => self.keyboard(*key),
            Hit::Search if activate => {
                match self.mode {
                    Mode::Select => {
                        self.action(Action::OpenSearch);
                    }
                    Mode::Themes if self.theme_table_preview => {
                        self.search_return = Mode::Themes;
                        self.mode = Mode::Search;
                    }
                    Mode::Help => self.help.searching = true,
                    _ => {}
                }
                None
            }
            _ => None,
        };
        if !self.mouse_layout_current() {
            self.mouse.borrow_mut().hits.clear();
        }
        result
    }

    fn mouse_layout_current(&self) -> bool {
        self.mouse.borrow().signature == self.mouse_signature()
    }

    fn hit_at(&self, event: Mouse) -> Option<Hit> {
        self.mouse
            .borrow()
            .hits
            .iter()
            .rev()
            .find_map(|(x, y, width, target)| {
                (*y == event.y && event.x >= *x && event.x - *x < *width).then(|| target.clone())
            })
    }
}
