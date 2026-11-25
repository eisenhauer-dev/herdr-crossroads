# Themes

See the [README](../README.md#configuration-and-complete-defaults-overview) for
setup/defaults and [architecture](architecture.md#themes-and-persistence) for the
theme-state and persistence flow.

By default, press `t` in Panes or Agents to open the scrollable theme list. While
editing search, `t` is ordinary text. Use `j`/`k` or ↑/↓ to change the pending
theme, then press Space (`Space: preview`) to preview the calling view: the
Panes table or the agent cards. Press Space again (`Space: back to list`) to
return to the theme list with the same pending theme. Neither press saves.

The preview uses the existing selection and filters, with themed search matches
and status colors. Its header shows the saved and pending themes. The preview
in Agents also keeps the stable blocked order and selected-only repository,
branch and title details. In either view, keyboard theme navigation changes
only the pending theme, not the pane selection or search filter. Enter saves
and returns to the calling view; Esc or `q` cancels and restores the previous
theme. Unless a control is table-specific, the table-preview controls below
also apply to the card preview.
Hover selects and expands a card without saving a theme or focusing Herdr.

[Keymaps](keymaps.md) can replace `select.open_themes`, `agent.open_themes`
and the six `themes` actions, including `open_help`, with one or two keys each.
Both views show the first effective key per displayed footer action, plus
configured arrows for navigation. Footer actions wrap intact across up to three
rows, separately from any notice. Default hints remain fully visible without
paging at 80×15 and wider sizes. Only oversized custom footers page
automatically every two seconds.

In either Themes view, `?` opens `Keys — Themes` with the effective Themes
actions and bindings plus separate fixed mouse controls. Help uses the pending preview palette and its own search;
default Esc or q returns to the same list/table preview, theme cursor and saved
choice without saving, canceling or focusing a pane. Pane query, selection and
viewport remain untouched. Esc during help search first ends editing, then a
second Esc returns to Themes. In pane/help search, `?` is ordinary text.
Keyboard theme navigation wraps in both directions: previous from Auto selects
`vesper`, and next from `vesper` selects Auto, in both list and table preview. The palette
changes immediately, but neither navigation nor preview toggling writes a theme
file. Keyboard Help navigation cycles only through matching entries, without
changing its query.
Enter in Help navigation executes the marked action **after restoring that same
Themes view**, so save/cancel/navigation/preview retain their normal meanings.
Hover highlights Help rows without executing them and previews themes without
saving. Unlike keyboard theme navigation, hovering a pane in the table preview
changes the pane highlight. A single left click executes the clicked Help action or immediately saves
the clicked theme. Fixed mouse Help rows are informational on click/Enter.
Clicking a pane in the table preview focuses it and closes Crossroads.
The theme-list heading's `keys` control opens Help;
footer controls work on one click. Clicking the table-preview search bar edits
the pane filter; Enter/Esc returns to the pending preview without saving.
The wheel scrolls only the active viewport in the list, table preview and either
search, keeping the pending theme and pane/Help highlight unchanged. It clamps
without wrapping; hover still changes the highlight, and keyboard navigation
brings the selected item back into view.
See [mouse controls and opt-out](keymaps.md#mouse-controls) for the full contract.
The table preview's search row has a right-aligned `MODE: THEMES` badge; help's
search row shows `MODE: HELP`, separately from `Keys — Themes`. These informational,
non-clickable badges reverse the active foreground/background colors, including
terminal defaults. The theme list has no search row and shows
`Themes · selected: … · preview: … · keys`.
In Agents and its search, an active status filter uses the [resolved status color](status-colors.md)
as the mode badge background. A preview opened from Agents still shows the neutral `MODE: THEMES` badge.

The picker offers Auto (Herdr) plus Herdr v0.9.1's 18 built-ins: `catppuccin`, `catppuccin-latte`, `terminal`, `tokyo-night`, `tokyo-night-day`, `dracula`, `nord`, `gruvbox`, `gruvbox-light`, `one-dark`, `one-light`, `solarized`, `solarized-light`, `kanagawa`, `kanagawa-lotus`, `rose-pine`, `rose-pine-dawn`, and `vesper`. `terminal` uses terminal default foreground and background and ANSI palette colors, not a fixed RGB approximation.

In the interactive popup, every non-terminal theme, including Catppuccin Mocha, paints the full frame with its Herdr v0.9.1 panel background and text color, including the theme list, table preview, blank rows, and space beyond the text. Mocha uses panel background `#181825` and text `#cdd6f4`. Selected rows retain their own highlight; following rows return to the theme background. Only `terminal` inherits the current terminal's default foreground and background (with reverse-video selection), whatever those defaults are. Non-interactive output remains plain text without ANSI styling.

All ERROR and INFO notice text replaces control characters with spaces before
clipping and renderer styling, including decoded escapes in theme names or unknown
JSON field names and failed-save messages. Such text cannot inject terminal
commands or extra notice rows; the renderer's own color and bold styling is retained.

At opening, Crossroads reads `theme.jsonc` once under `HERDR_PLUGIN_CONFIG_DIR`, or legacy `theme.json` **only if `.jsonc` is absent**. Both accept JSON plus `//` and `/* … */` comments and object/array trailing commas, but not other JSON5 syntax or duplicate fields. The schema is exactly one `theme` field naming an offered explicit theme, for example `{"theme":"dracula"}`. Missing files select Auto; there is no startup migration, write, or deletion. An existing invalid or unreadable `.jsonc` is never replaced by a legacy `.json` fallback.

Crossroads saves an explicit choice as a minimal `theme.jsonc`, without preserving comments. It writes and syncs a temporary file in the same directory and atomically renames it into place only after writing succeeds, so a failed replacement does not truncate the previous `.jsonc` choice. A legacy `theme.json` is left untouched by explicit saves. Explicitly saving Auto attempts to remove **both** `theme.jsonc` and `theme.json`; deletion failure is reported, even if one file was already removed. It does not pretend the switch succeeded: the picker stays open and the saved in-memory choice is unchanged. Saving keeps the previewed theme in the current popup and loads it again on later openings; unsaved previews affect only the current popup. Crossroads does **not** change Herdr's own config, theme, or terminal colors. A failed save/delete leaves the picker open with a bold, warning-colored `ERROR` notice on its own line above the key help; invalid or unreadable theme files remain untouched, use Mocha, and show the same kind of notice. Notices start with `ERROR` and omit configuration file names and paths. The notice never replaces the effective navigation or save/cancel help, including at 80×15; long notices may be clipped.

`ERROR` and `INFO` notices normally clear on the next keypress. While browsing
Agents, unbound keys leave both the notice and the scrolled viewport in place.

Theme errors alone retain the normal UI with Mocha fallback and pathless notices. When startup also detects keymap or status-color errors, all recoverable theme diagnostics appear on the [common configuration error page](keymaps.md#conflicts-and-error-page), which defines source rows, clipping, scrolling, fixed controls, and popup-size diagnostics. Duplicate occurrences and other reliably detectable field errors are collected together; an unreadable or unparseable file contributes only IO or syntax diagnostics, not invented field errors.

## Auto config-path selection

Auto selects the first available environment-based path, in this order:

1. `HERDR_CONFIG_PATH`.
2. `XDG_CONFIG_HOME/herdr/config.toml`.
3. On Windows, `APPDATA/herdr/config.toml`, otherwise
   `USERPROFILE/AppData/Roaming/herdr/config.toml`.
4. `HOME/.config/herdr/config.toml`.

It does not retry lower-priority paths after a selected file fails to load.
With no path, it uses Mocha. This is the read-only Auto lookup, not permission to
write host configuration.

Auto recognizes only a single literal `name = "…"` inside `[theme]`, with absent or false `auto_switch` and no additional theme settings or custom sections. Known themes must match the 18 built-in names exactly; `Auto (Herdr)` is only a Crossroads picker entry, not a Herdr theme name. It accepts only simple bare table headers and scalar assignments elsewhere (such as `[ui]` with `foo = 1`); malformed or unsupported syntax falls back to Mocha. This is a conservative choice recognizer, not full TOML validation. A single literal manual name outside the 18 offered themes (for example `catppuccin-mocha` or `Auto (Herdr)`) uses Mocha and shows a subtler, dim-colored `INFO` line above the retained key help at startup when Auto is selected and when the picker opens on or moves to Auto. Redrawing does not repeat the notice; a later Auto transition can show it again. This notice does not modify either theme file and is distinct from the `ERROR` notice for an unknown name *in* `theme.jsonc` or legacy `theme.json`. When the Herdr file is missing, unreadable, ambiguous, has unsupported syntax, uses a custom override, or SSH environment variables are present, Auto uses Mocha without this notice. It does not follow live auto-switching or custom Herdr tokens. See [status colors](status-colors.md) for precedence of the separate status overrides.
