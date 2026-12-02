# Keymaps

For setup and the complete defaults overview, see the [README](../README.md).
Developer test layers are described in [CONTRIBUTING](../CONTRIBUTING.md).

Crossroads reads `keymaps.jsonc` once when a popup opens, from the directory
injected as `HERDR_PLUGIN_CONFIG_DIR`. If that file is **absent**, it reads legacy
`keymaps.json` instead. A present but invalid or unreadable `.jsonc` file never
falls back to `.json`. With neither file (or no config directory), defaults apply.
Crossroads never writes, migrates, or deletes keymaps.
These plugin-owned keys control the open popup only. Herdr's `config.toml`
controls host launch shortcuts (`prefix+f`/`prefix+a` with current source setup);
changing one does not remap the other. See [launch setup](installation.md#keyboard-launch-setup).

## Schema and replacement

The root is an object with optional `select`, `agent`, `help`, and `themes` objects and an
optional `mouse_enabled` boolean (default `true`). Each
action takes an array of **one or two defined key strings**. The limit is checked
before deduplication: even `["q", "q", "q"]` is invalid. An action replaces its entire
default list; omitted actions retain their defaults. There is no disabling an
action, macro, sequence, or configurable search context. Repeated identical keys
within one action are deduplicated, preserving their order. Duplicate field names
at any level are errors, including escaped spellings of the same field name.
Enter is reserved: **any custom assignment to `Enter` is a configuration error**,
including explicitly restating a default binding. JSON-escaped spellings that
decode to `Enter` (such as `"Ent\u0065r"`) are rejected identically. There is no
additional accepted `Return`/lowercase alias. Built-in defaults still use Enter
for pane focus and theme save; Help has fixed Enter activation. Other action
replacement rules remain unchanged, including replacement of focus/save with
other keys. Omit those actions to keep their built-in Enter bindings.

JSONC accepts `//` and `/* … */` comments and trailing commas in objects and
arrays, but otherwise requires JSON: double quotes, commas between entries, JSON
numbers, escapes, and whitespace. JSON5 extensions such as unquoted names, single
quotes, hexadecimal numbers, `NaN`, and missing commas are not accepted. The same
syntax applies to the legacy `.json` files.

For example, this replaces movement bindings while retaining arrows explicitly
and assigns two keys to the Agents blocked filter:

```jsonc
{
  // Missing actions keep their defaults.
  "select": {
    "next_row": ["J", "Down"],
    "previous_row": ["K", "Up"],
    "open_help": ["?", "!"],
    "open_agent": ["A"],
  },
  "agent": {
    "open_select": ["S"],
    "filter_blocked": ["B", "!"],
  },
  "help": {
    "next_category": ["J", "Down"],
    "previous_category": ["K", "Up"],
  },
  "themes": {
    "next_theme": ["J", "Down"],
    "previous_theme": ["K", "Up"],
  },
}
```

## Actions and defaults

The popup calls these two views **Panes** and **Agents**. The configuration
contexts remain `select` and `agent`, and action IDs are unchanged.

### `select` — pane navigation

When the popup opens, Crossroads initially highlights the pane focused immediately
before opening it, using `focused_pane_id` from `HERDR_PLUGIN_CONTEXT_JSON`.
The table keeps its topology order and scrolls that row into view without changing
host focus. Missing or invalid launch context, a missing/non-string pane ID, or
an ID absent from the table retains the first-row fallback; an empty table has
no selection. This applies only at startup: later navigation, status updates,
and reconnect snapshots do not reset the highlight to the launch pane.

| Action | Default keys | Effect |
| --- | --- | --- |
| `next_row` | `j`, `Down` | Next visible pane |
| `previous_row` | `k`, `Up` | Previous visible pane |
| `next_tab` | `l`, `Right` | Next visible tab block |
| `previous_tab` | `h`, `Left` | Previous visible tab block |
| `next_workspace` | `Tab` | Next visible workspace block |
| `previous_workspace` | `Shift+Tab` | Previous visible workspace block |
| `open_search` | `f` | Edit the pane search |
| `reset_search` | `r` | Clear the pane filter |
| `open_help` | `?` | Open Keys help |
| `open_themes` | `t` | Open theme selection |
| `focus_pane` | `Enter` | Focus the selected visible pane and close |
| `close` | `Esc`, `q` | Close without focusing a pane |
| `open_agent` | `a` | Switch to Agents without changing host focus |

Pane, tab and workspace movement wraps in both directions through visible rows
or blocks, retaining topology order. Tab/workspace jumps select the first visible
pane of the adjacent block, including when wrapping from any row in the last
block. A single visible pane remains selected; a single block stays the target
block, with jumps selecting its first visible pane. No visible rows means no
movement. Navigation never focuses a pane.
Clearing the pane filter retains the last navigated stable pane ID. If a filter
hides that ID, the first matching row is displayed as a fallback without replacing
it; clearing the filter reveals the retained selection, not necessarily row one.
This applies equally to `r` and to executing the Panes reset-search entry from Help.

### `agent` — agent-pane navigation

Current source builds can start here directly with `--agent`; no argument starts
Panes. The manifest entries are `crossroads-agent` on Linux/macOS and
`crossroads-agent-windows` on Windows. Rebuild the binary and use the updated
manifest: published 0.3.1 does not support this flag. The launch-pane highlight is
retained only if it belongs to the Agents view; otherwise the first visible agent
pane is selected, or none for an empty view. `--agent` cannot be combined with
`--setup-keybind` in either order; neither setup nor runtime runs in that case.

The Agents view uses the same pane movement defaults (`j`/`k` or Down/Up) and
the same search, reset, help, themes, focus and close actions as Panes.
Tab and workspace jumps are Panes-only: by default `h`/`l`, Left/Right and
Tab/Shift+Tab do not move the selection in Agents, and these actions are absent from
Keys — Agents. Remove any `next_tab`, `previous_tab`, `next_workspace` or
`previous_workspace` entries from the `agent` object in the active keymap file
(`keymaps.jsonc`, or `keymaps.json` if `keymaps.jsonc` is absent). They now
report an unknown action there. The `select` equivalents still work.
Instead of `open_agent`, the Agents context has `open_select` (default `s`) to return to Panes.
Configure each context independently: `select.open_agent`
and `agent.open_select` replace the two switch bindings. Omitted `agent` actions
keep built-in defaults, not custom `select` replacements. Collision and key validation
rules are identical in both contexts.

Agents additionally provides these status actions (not available in Panes):

| Action | Default key | Effect |
| --- | --- | --- |
| `filter_all` | `a` | Show all statuses; retain text query |
| `filter_blocked` | `b` | Show blocked agents |
| `filter_done` | `d` | Show done agents |
| `filter_working` | `w` | Show working agents |
| `filter_idle` | `i` | Show idle agents |
| `filter_unknown` | `u` | Show unknown agents |

Each new popup starts with all statuses. Status and text filters intersect (AND).
Search in Agents includes the existing workspace, tab, pane and agent names plus
available repository **name**, branch and explicit task title metadata. Matching
remains case-insensitive subsequence matching within one field, never across fields;
absent metadata adds no search field. Search in Panes is unchanged. These fields use
the already captured snapshot/worktree data; typing and filtering add no queries.
Only explicitly associated metadata is used; missing, ambiguous or conflicting
values are omitted rather than inferred from paths or labels. See the
[metadata source and association rules](architecture.md#data-flow).
`r` clears only text, while `a` clears only status. Status actions are independently
remappable with the same replacement/conflict rules; Keys — Agents shows their
effective bindings and can execute them. The Agents footer groups all six
filters as `b/i/d/w/u/a: Filter` by default, including both effective keys for
any remapped filter that has two.
The active filter appears as `MODE: AGENTS [all]`, `[blocked]`, `[done]`, `[working]`,
`[idle]` or `[unknown]`. The badge for `[all]` uses the usual neutral inversion;
an active status uses the same color as the card status text (including any
[status color override](status-colors.md)) as its badge background. Switching to
Panes, Help or Themes preserves the filter; previews opened from Agents
apply both filters and the stable blocked order. Their badge
remains `MODE: THEMES`. Live status changes immediately update the matching set;
with an active status filter in Agents, a visible selected ID is retained, otherwise
selection becomes the first match or none. Filtering never focuses a pane.
An empty status is displayed and filtered as `unknown`, including for opening
members of Agents that survive reconnect without an agent name. Panes is unchanged.

The Agents view includes pane IDs with a detected nonempty agent name in the opening snapshot.
Detection first uses the matching snapshot `agents` entry's `display_agent`,
`name`, or `agent` string (in that order), then the pane's `display_agent` or
`agent` string. An empty chosen string is not an agent; status alone is not
agent detection. Display sanitization is the same as for Panes.
The views share a query; reconnect does not recapture membership. Only Agents
puts all blocked panes first, initially in topology order, followed by nonblocked
panes in topology order. Newly blocked panes append to the blocked segment;
duplicate blocked events do not move them. Leaving blocked restores the pane's
relative topology position among nonblocked panes; reentry appends again.
Transitions are tracked even in Panes, Help, Themes, or when search hides a pane.
Navigation, Help actions and theme previews use the same order as Agents.
Status reordering retains the selected pane ID, never jumps to a newly blocked
pane, and never changes host focus. Panes always retains topology order.
Switching retains the selected pane ID if visible, otherwise selects the first
matching pane, or none for zero matches. Switching never focuses a pane. `r` clears
the shared query outside search; while editing, all printable action keys are ordinary text.
Enter focuses only a visible candidate. Search returns to the originating view,
and Help and Themes preserve it. A theme preview opened from Agents uses that
view's membership and filters rather than all panes.

Panes retains its table columns and italic terminal headings (explicit ANSI
italic on/off; plain text stays unstyled). Agents instead stacks full-width cards,
without column or group headings. Each card shows agent/status and
`Workspace › Tab › Pane`. Only the selected card adds available `Repository:`,
`Branch:` and `Titel:` lines. Missing metadata and a title identical to the complete
location line are omitted. Each field is one line, clipped with `…` at whole
terminal grapheme boundaries; cards have two to five content rows, plus a blank
row between cards. Status colors and search highlighting use the active theme.
Themes previews show agent cards or the Panes table, depending on the calling view.
Navigation moves one card at a time in visible order, including after status reordering.
Scrolling advances by cards and accounts for the selected card's variable height;
keyboard navigation brings the whole selected card back into view.

Empty views retain the search bar, rules and footer (Panes also its headings). The message and
key hint are centered horizontally and together vertically in the available table
body: Panes shows `No matching panes`; Agents shows `No agent panes` when no
opening-snapshot member remains in the current topology, otherwise
`No matching agent panes` for an empty search result. Live agent-name changes do
not redefine that membership. Empty bodies have no pane mouse targets.
Hints show effective reset-search and mode-switch bindings; Agents without panes
only offers the switch back to Panes. During search, hints first say
`Enter/Esc, then` because bindings are text while editing. Theme previews
also name the effective cancel key to return to the calling view before those actions.
Long hints wrap at word boundaries to the table width; the complete message/hint
block remains centered, including search in a Themes preview at 80×15.
The existing 80×15 minimum is unchanged.

Live `pane.agent_status_changed` events update recognized statuses only on
existing agent-named rows with matching pane/workspace IDs. They cannot rename
panes, change Agent membership, or reset the query. Selection is reconciled when
an active Agent status filter hides the highlighted pane. After disconnect,
reconnect subscribes before taking a fresh snapshot and applies queued statuses
before installing it. Missing pane IDs disappear; a surviving opening member
stays eligible even if its new row has no agent name. Newly detected agents on
other pane IDs appear in Select but not Agent until reopening. Replacement rows
preserve the relative order of still-blocked members, remove vanished or no-longer
blocked members from that segment, and append newly detected blocked members in
the replacement topology order. They
reconcile selection to the current view/query/status filter (visible retained ID, first match,
or none), rather than restoring the launch pane. See [runtime details](architecture.md#live-status-and-reconnection).

### `help` — Keys navigation, not search input

| Action | Default keys | Effect |
| --- | --- | --- |
| `next_category` | `j`, `Down` | Move forward through visible help entries |
| `previous_category` | `k`, `Up` | Move backward through visible help entries |
| `open_search` | `f` | Edit the independent help search |
| `reset_search` | `r` | Clear the help filter |
| `close` | `Esc`, `q` | Return to the calling Panes, Agents or Themes view |

`?` opens help from Panes, Agents or Themes (list or preview); it does not close Help by default. All close/cancel
lists remain replaceable with one or two custom keys.

In Help navigation, fixed **Enter executes the marked visible action**. First
leave Help and restore the actual caller (Panes, Agents or the same Themes list or
preview, pending theme, pane selection, filter and viewport), then dispatch that
entry's action identity in the caller. No remapped physical key is synthesized.
For example, next-theme changes the pending Themes choice; focus-pane focuses
the selected pane; close exits; show-keys reopens the caller's Help. Empty help
matches have nothing to execute. Enter during Help search only ends editing;
press Enter again to execute. Workspace directions have separate entries so
each keyboard entry has exactly one action. Fixed mouse entries are informational
and do nothing on Enter. The Help footer shows `Enter: run`.

<a id="themes--list-and-pane-table-preview"></a>

### `themes` — theme list and preview

| Action | Default keys | Effect |
| --- | --- | --- |
| `next_theme` | `j`, `Down` | Next theme |
| `previous_theme` | `k`, `Up` | Previous theme |
| `toggle_preview` | `Space` | Preview the calling view (Panes table or agent cards), or go back to the theme list without saving or discarding the pending theme |
| `save` | `Enter` | Persist the choice and return to the calling view |
| `cancel` | `Esc`, `q` | Discard the preview and return to the calling view |
| `open_help` | `?` | Open Keys help for Themes without saving or canceling |

Keys help shows the calling context's actions and effective bindings, not
hard-coded defaults, plus a separate **Mouse (fixed)** section. Its header is
`Keys — Panes`, `Keys — Agents` or `Keys — Themes`; navigation
and search within help use the configured `help` bindings in either case.
Closing help without activation restores the caller, including the exact pane query, selection and
viewport and the theme cursor, list or preview state and saved choice. Opening or
closing help without activation neither focuses a pane nor saves or cancels a pending theme.

Existing search rows show a right-aligned informational badge: `MODE: PANES`,
`MODE: AGENTS [all]` (or the active status), `MODE: HELP` or `MODE: THEMES`. Search is an activity within its originating
view: pane search keeps `MODE: PANES` or the Agents status badge, and theme-preview search keeps
`MODE: THEMES`. Badges normally reverse the active colors. An active status
filter in Agents uses the resolved status color as its fill. For RGB fills, the badge
uses whichever of black or white has higher contrast against the fill; terminal
palette colors retain reverse video with the status color. Search text and
padding keep their normal colors. The badge is not clickable.
Plain-text output includes the same label without styling.
Populated queries scroll left when they overflow: the `Search:` label stays
visible and the query's newest complete graphemes fit before the mode badge.
Only the displayed query changes; filtering still uses the full query.
While editing search, the visible cursor follows the displayed query tail
(including typed trailing spaces), with a reserved cell before padding and the
mode label. Backspace naturally reveals earlier query text again.
Theme preview shows `MODE: THEMES`, not the badge of the calling view; independent help
search still shows `MODE: HELP`, separately from its caller header. The theme
list has no search row and identifies itself with its existing Themes heading.
Error and undersized pages have no search-row mode label.

Except for the Agents filter group, footers show the first effective key per
displayed action. Navigation actions additionally show a configured arrow binding
if it is not already first,
including custom workspace arrows. No arrow is added to the
actual bindings: replacing an action without arrows removes its default arrows.
Other second keys appear only in full Keys help, not footers.
Navigation search prompts still show both effective keys.
Footers reserve the required number of rows, up to three, while
retaining space for the table/list and any notice. Default bindings are fully
visible without automatic paging at the supported minimum size of 80×15 and at
wider sizes (for example, two Panes footer rows at 80 columns, two at 120,
and one at 240). Custom footers requiring more than that budget page every two
seconds. Oversized selected help entries also scroll automatically while the
viewport follows selection; wheel scrolling suspends that following until keyboard
input resumes it. Normal help entry navigation is unchanged. Plain-text footers
include all wrapped lines.

Within one action, `/` separates displayed keys, as in `j/↓`. Every footer action
uses `Keybind(s): action`, with direction markers after the colon and ` · `
between all actions in Panes, Agents, Help, and Themes (list or preview), for example
`j/↓: ↓pane · k/↑: ↑pane`, `h/←: ↑tab · l/→: ↓tab`, and
`Tab: ↓ws · Shift+Tab: ↑ws`. The tab and workspace arrows describe previous/next
vertical blocks. All displayed arrow key names use `↑`, `↓`, `←`, `→`.
The configuration spelling for a special arrow remains `Down` (or `Up`, `Left`,
`Right`); a collision diagnostic instead uses its display label, such as `↓`.
Typing `"↓"` in configuration is allowed, but binds the literal Unicode character,
not the special Down key, and replaces the action's default list like any other
character binding. Display labels are not configuration syntax. Custom lists use the same format, such as
`J/↓: ↓pane`. Help uses `j/↓: ↓move` and Themes uses `j/↓: ↓theme`;
Help reserves one footer row at 80 columns.
Each `Keybind(s): action` is indivisible, including spaces: a unit
that does not fit moves entirely to the next line. Separators appear only between
actions sharing a line, never at line edges. Footer units are not word/character
wrapped or horizontally scrolled.
Select footers omit `open_search`, `reset_search`, and `open_themes`; Help footers
omit `open_search` and `reset_search`, even with custom bindings. These actions
remain available, and the full Keys help entries, fixed search-editing hints,
and theme picker controls are unchanged.
Agent footers omit tab and workspace jumps, show the effective `open_select`
binding in place of `open_agent`, and wrap the `/`-separated `Filter` group as
one unit. Clicking a displayed filter key runs its specific action; the separators
and `Filter` label do not activate anything. Both switch actions also appear in
caller-specific Keys help with all effective bindings and can be executed there.
Keys help retains all effective keys (one or two) for its displayed actions.
A single custom slash binding is displayed as `/` in Keys help and search prompts,
for example `Search: / to search`; the default is now `Search: f to search` in
Select and Help. `/` no longer opens search unless explicitly configured.
If a custom action already uses `f`, also replace `open_search` in that context;
otherwise the usual effective-binding collision ERROR applies.
In multiple-key lists it stays
quoted, for example `'/'/s` or `s/'/'`, to distinguish the key from the separator.
Literal pipe remains displayed as `'|'`. These quotes are display notation only;
footer separator protection is unchanged. In the configuration the key strings
remain `"/"` and `"|"`; key identities, conflicts, and bindings are unchanged.

Keys help filters and highlights the displayed key labels and meanings with the
same case-insensitive subsequence search. Arrow labels (`→`, `←`) and quotes
around custom literal separator keys are searchable too,
including in wrapped custom-binding entries. Entries retain their original order.
Keyboard Help navigation wraps from the first matching entry to the last and vice versa,
with the viewport following selection. No matches leaves selection remembered
without moving; one matching entry remains selected. Keyboard Themes navigation also wraps
through all offered themes in either view, changing only the unsaved preview.
Configured navigation keys have the same wrapping behavior as the defaults.

## Key syntax

- A single printable character is written directly: `j`, `J`, `0`, `/`, `.`, `,`,
  `-`, `_`, `!`, `"`, `?`, `%`, `&`, `+`, `é`.
  Character bindings are case-sensitive. Space can be `" "` or `"Space"`;
  those are the same identity.
- Character validation uses Unicode 16.0 general categories from the pinned
  `unicode-general-category` 1.1.0 tables. A key must be one Unicode scalar;
  letters, numbers, punctuation, and symbols are allowed. Marks (`Mn`, `Mc`,
  `Me`), Other categories (`Cc`, `Cf`, `Cs`, `Co`, `Cn`), and separators (`Zs`,
  `Zl`, `Zp`) are rejected, except ASCII space (`U+0020`). This excludes standalone
  combining marks, format/zero-width controls, private-use and unassigned scalars,
  and other whitespace. Decomposed characters and multi-scalar emoji sequences
  are not single-character keys. This category policy is not a universal glyph
  visibility guarantee: fonts and terminals can render allowed scalars differently,
  and some allowed letters/symbols may look blank. It validates custom bindings
  only; terminal decoding and search-text handling are unchanged.
- Special identities include `Enter`, `Esc`, `Backspace`, `Up`, `Down`, `Left`,
  `Right`, `Tab`, `Shift+Tab`, `Space`.
- `Enter` is a built-in input identity, **not an allowed custom binding** in any
  context or action. Such assignments produce `Unsupported keymap keys` ERROR
  blocks with the mode, action and selected configuration source path.
- **No Ctrl or Alt binding is allowed in any context or keyboard protocol**:
  letters, arrows, and modified special keys are all configuration errors.
- Shift-generated printable symbols are stored as characters, for example `!`,
  not physical names such as `Shift+1`. Only `Shift+Tab` is a named Shift binding.
  No F-keys, other modified keys, or sequences are supported.

In both pane and help search, bindings do **not** run. Unmodified printable
characters, including `q` and `?`, become text; Backspace erases. Enter or Esc returns to
the respective navigation mode, retaining the text/filter. Ctrl/Alt input is ignored, including
an entire Alt-letter input. `Ctrl+j` (LF) does not end search and `Ctrl+h` (BS)
does not erase; neither is an artificial alias of Enter (CR) or Backspace (DEL).
In help search, the first Esc ends editing; a subsequent default Esc closes help
and returns to its caller. Help search never changes the pane filter.

## Mouse controls

Mouse capture is enabled by default on Linux, macOS ARM64/Intel and native Windows
10/11 x86_64. It requires the terminal/Herdr popup to deliver SGR mouse reports;
native verification limits below still apply. To opt out, add this root setting
to the plugin-owned `keymaps.jsonc` (or the legacy file when `.jsonc` is absent):

```jsonc
{
  "mouse_enabled": false,
}
```

Reopen the popup after editing. Only booleans are accepted; malformed settings
and duplicate fields are configuration errors. Disabled capture does not enable
or disable the application's `1003`/`1006` modes and ignores delivered mouse reports; keyboard controls
and custom bindings remain available. Crossroads does not write this setting.

- Hover highlights the row under the pointer without activating it: panes in
  Select/Agent/Search and theme-table previews, Help entries (also during independent
  Help search), or themes in the list. Hovering a theme previews its palette but
  never saves it. Agent hover selects and expands the card, keeping it visible.
  In Panes, an [italic branch line](worktrees.md#worktree-context) can appear
  below the highlighted row and belongs to the same pane's click target.
  Source headings shown when a filter hides a verified parent workspace are
  not clickable. A stationary pointer does not select or click a different
  pane that shifted beneath it when the branch detail moved. Agent cards also
  ignore repeated motion at unchanged coordinates after expansion or wheel
  scrolling. Highlighting does not change actual Herdr pane focus.
- A single left click immediately focuses the clicked pane and closes the popup,
  including filtered panes in Search and theme-table previews. Clicking a theme
  immediately saves that theme. Releases do not activate. Stale layouts and resize
  input are rejected; changing table views discards old hit regions. Agent selection,
  filters, status, metadata/expansion and size changes invalidate old card regions
  until the next layout. Every content row of a card activates its pane; blank
  separators do not. Pane clicks
  activate only visible targets; activation does not depend on a previous click or timing.
- Clicking a search bar activates editing and shows the query cursor. Pane and
  Help filters remain independent. Clicking the Themes table-preview bar edits
  the pane filter with the pending palette; Enter/Esc returns to the same Themes
  preview without saving or discarding that choice.
- To switch with the mouse, left-click the top-right **MODE** badge marked `▾`,
  then choose **Panes** or **Agents**. A check marks the current view. Switching
  uses the same selection rules and keeps the same query as the footer controls,
  without focusing a Herdr pane. Clicking the current view, clicking outside the
  menu, or pressing Esc dismisses it without passing that input to the table.
  Wheel and keyboard navigation do not reach the table while the menu is open.
  If the popup resizes while the menu is open, its choices are replaced with a
  dismissal hint. Esc or a left click only dismisses the menu, even if the
  press itself first detects the resize. To switch views after a resize, reopen
  the menu from the badge. Below 80 columns or 15 rows, the size notice shows
  the Esc hint; a left click also dismisses without activating the underlying view.
  A standalone Esc is recognized after the normal input timeout; queued
  continuation bytes take precedence until the menu is dismissed. While the menu
  is open or showing its resize dismissal hint, a new Esc starts a new input
  sequence after unfinished CSI or SS3 input, whether it is a standalone Esc
  or the start of a mouse report. If a raw Esc times out before its continuation
  arrives, it dismisses the menu once, with or without a resize. Late SGR
  mouse-report tails (`[<…M` or `[<…m`)
  and recognized CSI tails are consumed without triggering keys or clicks.
  This includes Kitty keyboard capability replies such as `[?0u` and
  keyboard reports that produce no action, such as `[1;6A`.
  This prioritizes input protection:
  freshly typed `[A` is byte-identical and is also suppressed, just as
  typed `[<` is treated as the start of a mouse report. If the bytes
  rule out a recognized tail, Crossroads replays the literal bracket and
  subsequent fresh input in order, as with `[` followed by Enter or `q`.
  A `[` or `O` already queued through the repaint continues the retained Esc
  as CSI or SS3, respectively. If only the timed-out dismissal Esc is pending,
  an `O` arriving after the repaint queue drains is handled as a fresh key.
  Once Crossroads recognizes a fenced terminal sequence, the timeout cannot
  turn its remaining bytes into keystrokes. When the menu closes, whether by Esc
  (including Kitty Esc) or a click to dismiss or switch views, presses already
  queued through the repaint cannot activate the table. A separate Esc queued
  through the repaint stays fenced even if the popup shrinks below minimum size
  and grows back. After the queue drains and even past the normal Esc timeout,
  `[` and `O` can still start CSI and SS3 sequences, respectively. A typed `O`
  in this case cannot be distinguished from a delayed SS3 introducer and is
  treated as part of the old input. A UTF-8 character started before or queued
  through the repaint is also ignored if it finishes later.
    After the queue drains, a byte that cannot continue the pending CSI or SS3
    sequence, SGR mouse report, or partial UTF-8 character is handled as fresh
    input. For example, Enter works after a queued `Esc O` (SS3) prefix or a
    queued mouse report that stopped before its `<` marker. Bytes that could
    continue the old input cannot be distinguished from its delayed tail.
  The badge is inactive while editing the filter or using Help or Themes.
- In Help, a single left click immediately executes the clicked action using the
  Enter origin/dispatch contract above, also while searching. The separate
  **Mouse (fixed)** rows document hover, left click and wheel behavior. They are
  informational: clicking them or pressing Enter does not dispatch an action.
  Mouse controls are fixed, not configurable bindings; only keyboard bindings are
  configurable (the existing `mouse_enabled` switch still opts out of all mouse input).
- Visible footer controls and the theme-list heading's `keys` control activate
  on one click, using their existing action identities, not configured key synthesis.
  Footer hits retain each rendered action's identity even when distinct bindings
  share a display label, such as special `Down` and literal `↓`.
  Search return/erase and configuration-error scroll/close controls are clickable.
  Actions absent from a footer (including theme opening and search reset) remain
  reachable through executable Help entries.
- Wheel down/up scrolls **only the active viewport**, one row (one Agent card) at a time, independently
  of remapped bindings. It preserves the selected/highlighted pane, Help entry or
  pending theme, even when that item scrolls off screen, and never changes actual
  host focus or saves a theme. This applies to Select and pane search, Help and its
  independent search (including wrapped entries), and the Themes list, table preview
  and preview search. The full query, editing focus and query cursor remain unchanged;
  typed `j`/`k` still enter search text. Scrolling clamps at the start/end without
  wrapping and is a no-op when all content fits or there are no matches. Rendering
  alone does not bring the selection back into view; keyboard navigation does.
  Unbound keys in Agent leave the scrolled viewport in place.
  Moving the pointer highlights the row under it in the scrolled viewport.
  Diagnostics retain viewport scrolling; undersized ordinary views remain inert.
- Header rules, group separators, noninteractive blank space and out-of-bounds
  coordinates do not select or activate anything. Hit regions are recorded by the
  actual rendered layout, including filtered/scrolled rows and terminal-cell widths
  for controls. Right/middle/modified buttons and button-held motion/drag/drop are not actions;
  no clipboard or context-menu behavior is added.

The terminal owns all-motion tracking (`1003`) and SGR coordinates (`1006`) for
unmodified no-button hover and clicks. Both owned modes are disabled on normal close, startup/action
failure and unwinding through the existing terminal guard, alongside cursor/Kitty
cleanup and saved Unix termios or exact Windows console-mode restoration. Unix
acceptance uses the narrow Darwin semantic-restoration rule below. These
are best-effort writes; forced process termination cannot run destructors.

Windows keeps `ENABLE_VIRTUAL_TERMINAL_INPUT` and VT output enabled. Mouse capture
also sets `ENABLE_MOUSE_INPUT` to request ConPTY mouse delivery, **always together
with VT byte input**, not the legacy-only `ReadConsoleInput` record path. Quick
Edit stays off; opt-out does not request mouse delivery. ConPTY translates its
outer tracking protocol (for example `1003;1006`) independently of the application's
inner `1003`/`1006` modes, including when restoring the original console flags.
Native tests query actual inner mode state (`DECRQM`) before capture, while active,
after drop and after panic, rather than assuming application escape bytes survive
ConPTY translation unchanged. They also require exact saved console-mode restoration.
Source evidence is Microsoft Terminal `v1.23.13503.0`:
[`SetConsoleInputModeImpl`](https://github.com/microsoft/terminal/blob/v1.23.13503.0/src/host/getset.cpp),
[`VtIo::Writer::WriteSGR1006`](https://github.com/microsoft/terminal/blob/v1.23.13503.0/src/host/VtIo.cpp),
and [`InputStateMachineEngine::ActionCsiDispatch`'s VT passthrough](https://github.com/microsoft/terminal/blob/v1.23.13503.0/src/terminal/parser/InputStateMachineEngine.cpp),
alongside Microsoft's [VT input contract](https://learn.microsoft.com/en-us/windows/console/console-virtual-terminal-sequences#input-sequences),
consulted 2026-10-28. This is mechanism evidence, not execution on every Windows build.

Mouse coverage is part of the **complete** keymap PTY gate, so existing Linux/macOS
build and installed-byte four-PTY gates include it. The native ConPTY acceptance
suite also exercises mouse search, origin-aware Help execution, theme preview/save,
wheel, filtered stable-ID focus, opt-out, reserved-Enter errors and cleanup, including
console-mode restoration during unwinding. Native macOS ARM64/Intel and Windows
Server preparation gates subsequently passed for `676c087` on 2026-11-04; see
[dated candidate receipts](releases.md#fresh-030-ci-preparation). This is not
Windows 10/11 execution or live Herdr mouse-routing proof. The user accepted the
existing Windows testing and waived additional Windows 10/11 managed-install/live-popup
tests; the [latest checkpoint](releases.md#latest-candidate-evidence-and-testing-acceptance)
records the successful ARM64 retry and final-tree CI requirement. Current Windows
preparation uses the GNU toolchain; historical MSVC successes do not validate it.
The [GNU collector contract](builds.md#windows-gnu-toolchain-and-attribution)
requires fresh native GNU CI with every existing gate and deadline retained.

## Conflicts and error page

Conflicts are checked per context **after all replacements**, including unchanged
defaults. The same key can be used in different contexts. Giving `next_row` the
key `k` also requires replacing `previous_row` so it no longer owns `k`. One
colliding key in a multiple-key list invalidates the **whole** keymap; there is no
partial application or fallback to defaults.

Empty lists, lists with more than two defined elements, unknown
contexts/actions/keys, invalid structures, duplicate fields,
syntax errors, read errors, and any Ctrl/Alt bindings open a
configuration error page instead of normal operation. Oversized lists are grouped
by mode, for example `ERROR: Maximum 2 keybinds per action - themes mode`,
followed by a plain list of affected actions such as `next_theme`.
The limit heading appears once per mode, with no table or counts.
Validation still counts duplicate and invalid elements before deduplication.
Every error kind has its own heading beginning `ERROR:`, for example
`ERROR: Unknown keymap keys - select mode` or `ERROR: Status colors invalid values`.
There is no umbrella heading or `Other diagnostics` section. Under each heading
is only a simple list of the relevant diagnostics. Distinct error kinds form
stacked blocks separated by horizontal lines. Collisions form one block per mode,
such as `ERROR: Keymap collisions - select mode`: each line lists the
competing actions first, followed by all shared keys for that exact action group,
for example `next_row, previous_row: A/B`. Exact groups merge; partially
overlapping groups stay separate. There is no collision table.
Collision keys use display labels: special arrows appear as glyphs, literal `/`
and `|` are quoted as `'/'` and `'|'`, and shared keys are joined with `/`.
For example, `next_row, previous_row: '/'/↓` is display notation, not a key string
to copy into configuration.
All known-mode keymap diagnostics put the mode **only in the heading**:
`Unknown keymap actions`, `Keymap structure`, `Unknown keymap keys`,
`Duplicate keymap fields`, and `Unsupported keymap keys` each use
` - select mode`, ` - agent mode`, ` - help mode`, or ` - themes mode`, as do limits and collisions.
Lists name the action first where applicable, with no repeated `mode.action`
or `mode:` prefix: `bad_action`, `next_row: expected nonempty key list`,
`next_row: unknown key "F1"`, or `next_row: "Ctrl+i": Ctrl/Alt bindings are not allowed`.
Root, read, syntax, and unknown-mode errors have separate general blocks.
An erroneous unknown-mode name remains in the relevant diagnostic, not in a
heading that pretends it is a supported mode. Duplicate-field scope comes from
the parsed structure; nested action locations and duplicate root names remain useful diagnostics.
Theme and status-color duplicate diagnostics use the same normalized location
style: `duplicate field theme` or `duplicate field working` at the root, and
`extra.nested[0]: duplicate field field` for a nested duplicate, without a `$` prefix.
Every file-related ERROR block has **one source row immediately below its
heading**, before its diagnostic list. It shows the filename in normal text,
then two spaces and the full selected file path in the active theme's dim color.
The full path includes the filename too, for example
`keymaps.jsonc  /home/user/config/keymaps.jsonc`. This applies
to read and syntax errors too: the source is `.jsonc` when present, or legacy
`.json` only when `.jsonc` is absent. A present invalid or unreadable `.jsonc`
never falls back. The same file may have multiple blocks for different error
kinds or modes; each block has its own single source entry. Diagnostic lines
never repeat the configuration path. Paths come from file selection, not from
parsing error text; directly parsed or absent configuration has no invented source.
The source row never wraps. Long paths clip on the right with `…`, using Unicode
cell widths, while preserving the filename where possible. If only the filename
fits, the path is omitted; a clipped path also needs at least one visible path
grapheme before its ellipsis (two cells for a wide first grapheme). The row never
adds two spaces followed by an isolated clipping ellipsis. Popups narrower than
the filename clip it safely too.
Plain-text output uses the same single clipped row, without styling.
The source row scrolls with its block, without path continuation rows.
The popup-size block has no source row. Contexts, actions, key identities,
syntax locations, and reasons remain in the diagnostic lists.
Every visible block heading uses the active theme's bold ERROR notice color; details retain
the normal text color and the theme background is unchanged. Plain-text output
also includes each block heading, without terminal styling or popup-height padding.
Block headings and wrapped details scroll with fixed ↑/k up and ↓/j down, independently of all
configured bindings; Ctrl/Alt+j/k do not scroll. The footer shows
`↑/k: scroll up · ↓/j: scroll down · Enter/Esc/q: close`.
At three or more rows, this footer is anchored at the absolute bottom of the
popup, with a full-popup-width horizontal separator immediately above it.
Neither the footer nor its separator scrolls; short content leaves blank space
above them. Narrow popups clip headings and the footer to fit.
Fixed Enter/Esc/q closes without pane focus, regardless of the faulty bindings.
When interactive content is below 80×15, this common page adds a first block,
`ERROR: Popup too small`, alongside all configuration errors. Its details state
the required and actual content dimensions and advise enlarging and reopening
the popup. For example, 67×12 content shows `need 80x15; actual 67x12.` and
`Enlarge popup and reopen.` Outer popup dimensions are not the content dimensions.
Resizing updates the actual dimensions and removes this block once both minimums
are met; all configuration diagnostics remain scrollable. Noninteractive output
does not add this size block.
Very small popups can only show a portion of the diagnostics at a time; at heights
of one or two rows, affected actions or other diagnostics take
precedence over headings and the close/scroll legend, with a bold ERROR marker
on each visible diagnostic row, starting with the size diagnosis when undersized.
At these heights, block separators and source rows are omitted along with
headings, so diagnostics remain reachable without scrolling through long paths.
At three rows, one content row scrolls through
block headings and diagnostic details above the fixed separator and footer.
An unknown context does not produce redundant unknown-action messages for its
contents; those contents are still checked for invalid structures and keys.

The ordinary too-small page is outside the keymap contexts: Enter/Esc/q close
it without focusing a pane; other keys, including arrows and j/k, are inert.
If resizing hid an open mode menu, the notice instead says to dismiss the menu
with Esc. Enter and q do nothing until dismissal; the first Esc dismisses the
menu without closing the popup, then the usual close controls apply.
The notice starts with `ERROR:` in the active theme's bold error color,
retaining the theme background. It shows the required 80×15 content size,
actual dimensions, and an instruction to enlarge the popup and reopen it.
Plain-text output also includes `ERROR:`. At one or two rows, the notice uses
compact text for the dimensions and prioritizes the Esc hint while the menu
is hidden. Narrower widths clip the text.
Startup collects all independently detectable errors across keymaps,
[theme](themes.md), and [status colors](status-colors.md). Keymap or status-color
errors open this common page instead of aborting; theme errors are included when
that page is open. Theme errors alone retain the normal UI, using Mocha and an
ERROR hint. Unreadable or unparseable files contribute IO or syntax diagnostics,
not invented field errors. Recoverable object fields, including duplicate
occurrences, are all validated. A present invalid `.jsonc` never falls back to
legacy `.json`.

## Terminal limits

On Linux/macOS an interactive popup queries local Kitty keyboard-protocol support.
A valid response within the 100-ms opening probe activates Kitty disambiguation
with its own push; normal closing and error unwinding pop that change. Without
a response, Crossroads uses classical input, **not** a modifyOtherKeys fallback.
An answer arriving after the probe does not switch that popup to Kitty. User
input received before the answer is retained and processed after the probe.
It decodes CSI/SS3 arrows, Ctrl/Alt arrows, and Kitty CSI-u input.

Recognized Ctrl/Alt events are ignored by action resolution and both searches;
their protocol sequences are consumed without leaking into search text.
Configuration rejection is global and does not depend on Kitty detection.
Raw input cannot distinguish physical `Ctrl+i` from Tab (HT) or `Ctrl+m` from
Enter (CR). Prohibiting configuration of the chord does **not** make it possible
to reliably ignore that physical key: HT still navigates as Tab and CR can focus
as Enter in Select. In search, CR still finishes search and HT is ignored.
Kitty-encoded Ctrl identities, when actually delivered distinctly, are ignored.
The current live environment cannot distinguish these physical aliases; no
cross-OS live verification is claimed. Raw BS versus DEL and LF remain unchanged:
BS (`Ctrl+h`) is not a Backspace alias, and LF (`Ctrl+j`) is not an Enter alias.

A raw standalone Esc waits for the fixed **100-ms** ambiguity deadline. A
complete Alt-letter input does not wait out that deadline. Rapid Esc followed by
a letter can therefore be interpreted as Alt in classical input; send Esc alone
and wait when the intention is to return/close.
A second raw Esc within the interval emits the first Esc immediately and starts
a fresh 100-ms interval for the second. If the popup remains open, a subsequent
CSI/SS3 arrow is decoded as an arrow, not inserted as search text.

Herdr 0.9.1/0.9.3 source inspection found semantic popup key routing before
ordinary host bindings and recoding according to the inner PTY mode; its embedded
Ghostty VT supports Kitty query/push/pop. This is **source evidence, not a live
Herdr compatibility test**. An inner Kitty protocol cannot restore identity
already lost at the OS, outer terminal, or host shortcut layer. There is no
universal guarantee for every physical key combination.

Verification sources: [Herdr v0.9.3 input routing](https://github.com/herdrdev/herdr/blob/v0.9.3/src/client/shell/input.rs#L503-L578),
[recoding](https://github.com/herdrdev/herdr/blob/v0.9.3/src/input/encode.rs#L304-L342),
[Ghostty VT](https://github.com/herdrdev/herdr/blob/v0.9.3/vendor/libghostty-vt/src/terminal/stream_terminal.zig#L4702-L4732).

### Windows preparation verification

The Windows implementation uses native console modes and VT input/output, not `stty`.
It saves/restores the original input/output modes, uses native terminal sizing
with an 80×24 fallback, and does **not** send Kitty query/push/pop sequences.
Shared decoding and keymap rules remain in place; this is not a guarantee that
Windows delivers every key identity or resolves the classical aliases above.

The prepared native gate is `python -B scripts/build-windows.py` from the repository
root with [native builder prerequisites](builds.md#windows-preparation-not-certification).
It runs selected Rust suites and `tests/test_windows_acceptance.py` with the
final-linked release executable, compiled fake Herdr CLI, and native ConPTY test
executable selected by the helper. The acceptance harness covers console-mode
restoration (including queried inner mouse modes), and the selected Rust groups
include mouse/layout/action, reserved-Enter and default-search policy regressions.
The acceptance harness also covers
search/help/themes/navigation, resize/close, filtered stable-ID focus,
status disconnect/reconnect/resnapshot, noninteractive EOF/missing CLI and theme
save/reopen/Auto removal. Pipes and CLI are fake-host fixtures, not a real Herdr
server/client. After packaging, the helper also installs in a temporary checkout,
checks exact executable bytes, and repeats acceptance on that installed binary.
Preparation also runs native CLI dispatcher tests, the portable setup-helper suite
and `tests/test_windows_keybind.py` (ACLs/staging, sharing, pinned ancestors,
reparse/hardlink/read-only refusal and partial-failure recovery), each within a
60-second command deadline. Both acceptance passes test manifest dispatch without
an `.exe` suffix and opt-in/idempotent Windows binding setup in a temporary checkout.
Native dispatcher and ACL/setup checks passed on 2026-11-10 in
[Windows run 42800411454](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42800411454),
whose checkout `2212a5c4c642fea8c432b5558d546e4be1306012` has the same tree as
source `f7101d454f583ce9962c98f4256bcddb9692460a`; see the
[source-pinned release receipts](releases.md#031-current-preparation).
The later [PR #20 Windows run](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/42831284072)
also passed, including the post-tag legacy-ACL append integration checks.
Recheck later changed trees; Linux skips of Windows-only APIs do not validate
Windows behavior. These checks do not reload Herdr or edit personal host config.
The Unix four-PTY commands below are not Windows gates; a plain Windows
`cargo test` does not run this ConPTY suite (its console test is ignored unless
explicitly launched by the harness).

Each acceptance method runs in a separate process with a 30-second deadline,
including cleanup. The suite stops on the first failure. `scripts/windows-process.py`
logs command start/end, PID, exit code and elapsed time; on timeout it attempts
`taskkill /T /F` with a five-second deadline, then kills/reaps the direct child
with a further five-second deadline. Cleanup failures are reported, not ignored.
Captured command output uses temporary files; after command exit or cleanup, the
supervisor snapshots their byte counts and reads at most the first 1 MiB per
stream by default; only final `objdump -p` PE inspection uses 4 MiB per stream.
It reports truncation on stderr when a snapshot exceeds the selected bound, even
for successful commands. The builder rejects required evidence reaching that
bound, including an exact-bound capture, rather than parsing potentially partial
output. Later
writes are excluded, so a surviving inherited writer cannot prolong capture or
grow its in-memory result without bound. This does not cap temporary-file disk
usage while a command or surviving writer runs. Rust test groups and distribution
checks have 60-second deadlines, each acceptance pass has 240 seconds, and other
helper commands have 300 seconds. The workflow's overall 30-minute limit is unchanged.

The ConPTY fixture keeps its startup pipe ends until `CreateProcessW` completes
and drains output on a separate thread during startup and teardown. Its progress
messages distinguish child exit, `ClosePseudoConsole`, and reader shutdown.
The latter API can block on older Windows; the process deadline, **not** the
reader's five-second join, bounds that call. See Microsoft's
[session lifetime guidance](https://learn.microsoft.com/en-us/windows/console/creating-a-pseudoconsole-session)
and [shutdown contract](https://learn.microsoft.com/en-us/windows/console/closepseudoconsole)
(consulted 2026-10-21). The native mode test reports the standard-handle value,
console mode and Win32 error on failure; it still requires real console handles
before entering the terminal and verifies exact restoration afterward.

The fixture sets `STARTF_USESTDHANDLES` with null standard handles so Windows
connects them to ConPTY instead of copying redirected parent handles, even with
`bInheritHandles=False`. This addresses the mechanism described by a Microsoft
Terminal maintainer in [discussion 15814](https://github.com/microsoft/terminal/discussions/15814#discussioncomment-6684982)
(2021-09-20; consulted 2026-10-21), alongside Microsoft's
[null-handle attachment contract](https://learn.microsoft.com/en-us/windows/console/getstdhandle#attachdetach-behavior).
An additional native regression explicitly redirects the Python parent's three
standard streams and requires the unchanged mode/restoration test to pass through
ConPTY. No `CONIN$` fallback or plain-input substitution is used.

`Console.until` checks emitted label runs, ignoring only complete SGR styling
sequences, including those fragmented across reads. Cursor/erase commands,
newlines and other controls remain boundaries; control-string payloads are not
labels. OSC ends at BEL or ST (`ESC \`); DCS/SOS/PM/APC remain hidden through
BEL and end only at ST. This is not current-screen reconstruction and does not
join labels across cursor movements or redraws. Protocol-byte checks use `raw=True`.
Returned output and timeout/EOF diagnostics retain the original bytes; output
resets and the five-second default deadline are unchanged. Portable regressions
in `tests/test_windows_support.py` exercise the actual wait loop without invoking
native APIs.

**Native Windows CI passed on 2026-10-21** in
[run 39619790130](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/39619790130)
for head `6c464a7` (actual PR merge checkout recorded in
[build evidence](builds.md#successful-windows-preparation-evidence)). All seven
acceptance checks passed on both final-linked and byte-identical installed
executables, including theme save/replace/reopen/Auto removal. All ten distribution
checks passed, including pin rename, junction swap and existing DELETE-handle
rejection. The watchdog suite's POSIX-only skip did not skip a native acceptance
check. This is Windows Server 2025 build `10.0.26100` fake-host evidence, not a
Windows 10/11 or actual-Herdr certification.

Earlier failure history remains useful for the fixture contracts: the first two runs
reached the 30-minute job timeout. The supplied evidence for
[run 39603155778](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/39603155778)
at `343144f` shows failure in 2m 50s: all nine watchdog checks, native Clippy,
compilation and selected Rust suites passed, but initial `GetConsoleMode` still
failed before terminal entry. Rust output bypassed ConPTY; cleanup completed
immediately after the five-second capture timeout, and no artifact was uploaded.
This verified bounded teardown/fail-fast, not console restoration. The supplied
[run 39605428457](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/39605428457)
at `bcbd93e` subsequently passed redirected-parent stdio, exact console-mode
restoration, filtered stable-ID focus, live status disconnect/reconnect/resnapshot/
quit, and noninteractive startup/EOF/missing CLI. It failed in 3m 38s at the
search/help/themes/navigation test's `codex` assertion: ConPTY emitted `cod`, SGR
color/underline changes, then `ex`, so the visible label was correct but the raw
substring was absent. Teardown was clean and no preparation artifacts were
uploaded. Supplied evidence from
[run 39614583553](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/39614583553)
at `6623013` confirms the SGR-aware matcher passed the search assertion, alongside
the earlier console, stable-ID focus, reconnect and noninteractive checks. It
failed in 2m 56s at `console.until(b"too small")` after resizing to `60x12`:
the UI correctly emitted `ERROR: Crossroads needs minimum content size 80x15.`,
`Your content size is: 60x12.` and close instructions, not that stale substring.
The acceptance test now checks those minimum/actual dimensions and close
instructions, retaining resize recovery and the existing successful-quit check;
supplied [run 39617733551](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/39617733551)
at `b536649` passed all seven native acceptance tests, including resize/close and
theme save/replace/reopen/Auto removal. It failed in 3m 00s at the distribution
suite's pinned-directory rename assertion (seven of eight distribution tests
passed). That failed run did not reach the installed-binary second pass; the
subsequent successful run above passed the access-mask correction, expanded
regressions and both acceptance passes.
Portable synthetic PE/workflow and supervisor checks are not Windows 10/11
certification. Published 0.3.1 includes Windows x86_64 GNU binaries, but publication
does not expand that verification scope. Separately, on 2026-10-28 the
user reported successful basic source-build/link/popup use with real Herdr 0.9.5
on a physical Windows 11 PC. The exact OS build and per-function checklist were
not recorded, so this does not establish every key/theme/resize behavior on that
PC, Windows 10 coverage or managed installation. On 2026-11-10 the user additionally
confirmed successful keybinding setup and `prefix+f` launch after the Herdr menu's
**Reload config** action with an updated source/linked checkout; the exact Windows
build was unrecorded. This does not establish all key/theme/resize behaviors.
On 2026-11-04 the user accepted
the existing Windows tests as sufficient and waived additional Windows 10/11
managed-install/live-popup testing, not licensing or release review. This is not
new execution evidence or certification. See
[installer/entrypoint limitations](installation.md#windows-preparation-limitations)
and [remaining gates](builds.md#windows-preparation-not-certification).

## Agent verification coverage

This maps current source assertions to their configured CI entry points, not to
successful native execution. **Same-revision Linux x86_64, Windows x86_64 GNU,
macOS ARM64 and macOS Intel CI runs remain open for the Agent changes.** Older
release receipts above do not validate this tree. Local fake-host tests do not
close real-Herdr, managed-install, physical-terminal or external native gates.

### Platform invocation

| Platform | Workflow → required test invocation |
| --- | --- |
| Linux x86_64 | [Linux workflow](../.github/workflows/ci.yml): `cargo test --locked`, PTY-reader regressions, portable ConPTY-reader regressions and setup-helper tests; `scripts/build-linux.sh` runs all four complete PTYs before packaging. `tests/test_release_install.py` repeats all four against installed package bytes. |
| macOS ARM64 and Intel | [macOS workflow](../.github/workflows/macos.yml): separate native `aarch64-apple-darwin` and `x86_64-apple-darwin` matrix entries run `cargo test --locked`, PTY-reader and setup-helper regressions. `scripts/build-macos.sh` → `scripts/build-macos.py` runs all four complete PTYs; installed-package acceptance repeats them. Neither architecture substitutes for the other. |
| Windows x86_64 GNU | [Windows workflow](../.github/workflows/windows.yml): portable ConPTY-reader regressions, then `scripts/build-windows.py`. The builder retains existing Rust/keymap-policy groups and adds Agent selection, presentation and topology groups, plus native setup/dispatcher checks. `tests/test_windows_acceptance.py` runs against both final-linked and installed bytes through ConPTY/named-pipe fixtures. Unix-only tests are not made native Windows tests by selecting their parent group. |

[Workflow contracts](../tests/test_ci_workflow.py),
[macOS contracts](../tests/test_macos_workflow.py),
[Windows contracts](../tests/test_windows_workflow.py) and
[builder regressions](../tests/test_windows_provenance.py) check invocation/order,
including both Windows acceptance passes and unchanged deadlines. These are
textual/fixture checks, not a YAML schema validator or an Actions execution.
The public-only workflow guards and existing installed-package gates are unchanged.

### Membership, launch and navigation

- [Topology tests](../tests/unit/topology.rs) and
  [selection tests](../tests/unit/selection.rs) assert opening membership,
  detection precedence, own-pane exclusion, stable-ID switch retention and
  first/none fallback without host focus. [Startup tests](../tests/startup.rs)
  cover Select/default and direct Agent launch/context handling on Unix;
  [CLI/dispatcher tests](../tests/setup_dispatch.rs) reject invalid setup arguments.
  [Manifest contracts](../tests/test_windows_workflow.py) check all platform entry
  points, Windows `.exe`, `--agent` and preserved popup dimensions.
- [Agent selection tests](../tests/unit/selection/agent.rs) cover remapped
  switches/card navigation, rejected Agent jump remaps with Select unchanged,
  ordinary action characters during search, shared query,
  effective Help/footer keys, Help execution, theme save/cancel/preview/search
  origin, visible-only focus and discarded switch hit regions. The complete
  [keymap PTY](../tests/pty_keymaps.py) repeats direct starts, default/remapped
  switches, ignored Agent jump keys, and modal/filter returns in classic and Kitty modes.

### Status, reconnect and metadata

- [Agent selection tests](../tests/unit/selection/agent.rs) exercise initial
  blocked partition, append/repeat/exit/reentry order, hidden/modal transitions,
  replacement snapshots, disappeared members and stable selection. They also
  cover every status filter, unknown/empty status, text/metadata AND matching,
  independent resets, fresh-popup defaults, modal retention and live reconciliation.
- [Reconnect tests](../tests/unit/runtime/reconnect.rs) exercise queued events
  and replacement snapshots through the Unix runtime; the keymap PTY adds socket
  reconnect and excludes disappeared panes/new assignments. Windows ConPTY
  acceptance adds blocked-first order with retained selection, disconnect and
  resnapshot, vanished-pane removal and exclusion of a newly assigned agent.
- Topology tests cover optional/sanitized explicit title, repository and branch,
  ambiguous/missing/conflicting evidence, unchanged Select data and query counts.
  Agent selection and [render PTY tests](../tests/pty_render.py) exercise metadata
  search without extra queries. Windows ConPTY acceptance checks selected metadata,
  title search and unchanged Select search. Its two-workspace fixture requires
  exactly one opening snapshot and one startup worktree lookup for each of `w1`
  and `w2`, with no later lookups during filtering or modal/view switches.
  Unix-only ambiguous worktree CLI fixtures remain Unix coverage.

### Rendering, pointer safety and empty views

- [Card tests](../tests/unit/presentation/agent.rs) assert selected-only optional
  details, omitted duplicate title, sanitization and whole-grapheme clipping,
  variable-height viewport/wheel recovery, card-by-card navigation, hover
  expansion/stationary-pointer stability, themes and stale geometry rejection
  after selection/filter/status/metadata/resize changes. Agent selection tests
  cover visible Enter/click activation; ConPTY repeats filtered card click and
  Enter stable-ID focus through the native transport fixture.
- [Table tests](../tests/unit/presentation/table.rs), card/footer tests and the
  render PTY cover italic Select headers/reset isolation, centered no-agent versus
  no-match states, effective reset/switch/cancel hints, inert empty bodies,
  card-versus-table theme previews, minimum 80×15, wider layouts and resize.
  [PTY reader regressions](../tests/test_pty_readers.py) reject stale status/query/
  selection/cursor frames. [ConPTY reader regressions](../tests/test_windows_support.py)
  reject stale filters, queries, selections, panes and details, incomplete card
  locations, and fragmented input without resetting the five-second deadline.
  Captured 80×15 and 120×30 Select frames also validate centered empty messages
  and hints without treating their text as pane rows or accepting stale body rows.
  Native ConPTY smoke checks are not the complete Unix PTY color/resize matrix.

### Conflict-safe launch setup

[Portable setup tests](../tests/test_setup_keybind.py) cover both free/correct/mixed
bindings, conflicts on either key, wrong commands, duplicates, byte/comment
preservation and refusal before staging. [Windows setup tests](../tests/test_windows_keybind.py)
add native ACL/identity, sharing, ancestor/reparse/hardlink/read-only refusal and
failure recovery. Dispatcher and ConPTY tests cover executable resolution and
opt-in/idempotent setup without runtime queries or host reload. Platform workflows
invoke their applicable helper tests (Windows through its builder); Linux skips
of native APIs are not Windows evidence.

## Local verification

Run from the repository root on Linux with Cargo, Python 3.11+ (standard library
only), and the pre-created `/tmp/opencode` directory. These isolated harnesses
use fake Herdr executables and sockets, not real Herdr processes or plugin activation.

`cargo test` covers the keymap, input, action, search, selection, theme, runtime-status
and other unit suites under `tests/unit/`, `tests/configuration.rs`, and startup tests.
The Linux startup tests run the latency/render PTYs and **only the input-protocol
subset** of `pty_keymaps.py` (`--input-protocol`). They do not run the complete
keymap PTY or `pty_hints.py`. The complete keymap and hint PTYs are separate
**mandatory release gates**, not optional substitutes for Cargo tests.

The Unix pane-list parser fixture executes an immutable checked-in shell launcher
and changes a separate response script read by `/bin/sh`. Its regression keeps a
response writer open during execution, modelling a writer inherited by a concurrent
child before exec. This avoids executing a writable inode (`ETXTBSY` on Linux)
without retrying commands or changing production error handling.

Run all four complete PTY harnesses against a freshly built release binary:

```sh
cargo fmt --check
cargo test
python3 -B -m unittest discover -s tests -p test_pty_readers.py
cargo build --release --locked
python3 tests/pty_latency.py target/release/herdr-crossroads
python3 tests/pty_render.py target/release/herdr-crossroads
python3 tests/pty_keymaps.py target/release/herdr-crossroads
python3 tests/pty_hints.py target/release/herdr-crossroads
```

The render gate checks effective foreground/background inversion on exactly the
neutral mode-badge cells in Select and Agent (including search), Help (including search), and Themes
table preview, at minimum and wider sizes with Mocha, Latte and terminal-default colors.
Agent card checks at 80×15 also click a footer filter and check that the active
badge uses the status fill and contrasting text without tinting the search prompt,
padding, or following row.
Each mode-color transition waits for a complete draw with the expected search-row
position, exact query/prompt and editing cursor (or the search-free Themes list),
not an output gap or a mode badge alone. Deterministic reader regressions replay
stale, delayed, coalesced and fragmented draws, preserve read-ahead, and reject
missing transitions within the unchanged three-second deadline; matching state
still undergoes the per-cell badge-color assertions. This covers a reader race
consistent with the ARM64 preview-frame failure, not proof of its native scheduling cause.
It also checks complete Select/Agent empty-state frames with remapped reset/switch
keys, no-agent versus no-match messages, centered body content, inert body clicks,
unchanged borders/search/footer, and Select italic heading cells without padding/body/footer
style leaks. Panes context checks verify that the whole branch text is italic
under the highlighted row, without styling the indent or padding. Agent Card
checks cover selected-only repository/branch/title details,
location, title clipping, hover expansion, stationary reports, keyboard navigation,
card-by-card wheel scrolling/clamping with an off-screen selection and keyboard
recovery, origin-specific Themes previews and no additional metadata queries.
They also exercise repository/branch/title search, unchanged Select search, AND
status filtering, separate text/status resets and filtered Help/Themes returns.
These checks cover 80×15, wider views and resize recovery with Mocha,
Latte and terminal-default colors. A complete 80×15 Themes-search frame also checks
wrapped hints with long reset/switch/cancel bindings without clipping instructions.
Reader regressions cover both italic resets
(`23` and `0`) and preservation across color changes, cursor movement and erasure.
The complete keymap PTY additionally checks direct `--agent` starts with agent,
nonagent and missing launch-pane IDs; default/remapped switches and independent
Agent movement in classic/Kitty input; shared query/reset and no-match Enter;
caller-specific executable Help and Themes return; and live status/reconnect
without recapturing opening membership. The reconnect case checks blocked-first
Agent order, duplicate events and retained selection across updates received in
Select, whose topology order remains unchanged, and a replacement snapshot with
a surviving blocked member. These are fake-host Linux/Unix harness
contracts, not native macOS/Windows, installed-binary, or live Herdr acceptance
for the Agent feature. The existing full release gates still apply to changed trees.
Reader regressions cover SGR reverse/reset state and reject inversion leaking
into padding or following rows; cursor movement and erasure do not reset styling.
Agent filter reader checks reject stale status badges, queries, selections and
editing cursors in coalesced or byte-fragmented draws, retaining the next draw.

The Python reader regressions use closed pipes to check immediate EOF failure
before a required marker and termination of frame/tail drains after EOF. Real
PTY children also check post-exit cursor/Kitty restore output, parent slave
ownership through the final drain, and descriptor cleanup on normal exit,
abort, timeout, assertion, and setup failures (including repeated cleanup after
descriptor reuse). Popup exit waits also read pending output, so an intermediate
repaint larger than the PTY queue cannot block the child before exit; a synthetic
child exercises this backpressure in both classic and Kitty modes.
Timing cases send and await complete frames for ordinary context/search preparation
actions separately and assert the final context and query before checking ignored
input or Esc timing. Escape/protocol sequences remain single writes. Complete
Alt-letter and double-Esc arrow checks retain the 95-ms bound, measured through
the matching complete frame without the output-gap reader's extra 10-ms quiet
wait. Alt input must preserve the search screen; the arrow must reach Select with
the expected selected pane, not merely an intermediate navigation frame. Failures
report the measured elapsed time; native scheduling can still exceed this bound.
The popup's draw reader batches ready bytes instead of issuing a readiness check
and read for every byte. It retains read-ahead per popup, splits at complete cursor
markers, and preserves receive timestamps for buffered draws. This avoids charging
thousands of reader system calls to a complete sequence's latency without losing
later frames. Reader regressions check batching and retained frames, reject buffered
early navigation even after delayed processing, and confirm that a modelled 100-ms
response delay still exceeds the unchanged 95-ms fast-input bound. Precise timing
predicates use a deterministic clock and scheduled input, not Python-thread wake-up
times. Real socket/PTY frame separation and lifecycle checks remain separate;
the full native PTY gates still measure actual elapsed time with unchanged bounds.
Mouse search/action preparation also awaits complete draws: typed queries require
their exact search row and editing cursor, and search return requires the navigation
footer and hidden cursor before the Help click. The shared `MODE: PANES` badge
alone cannot distinguish editing from navigation. Deterministic regressions replay
delayed, coalesced and fragmented typing plus stale search/Select repaints, retaining
the original three-second deadline and read-ahead rather than waiting for quiet.
Search-wheel PTY checks require the unchanged query, editing cursor and preserved
filtered highlight together, in both directions, for pane, independent Help and
theme-preview search with remapped navigation bindings. Reader regressions reject
selection-changing wheel repaints and incorrect queries/cursors without extending
the deadline. Compact Unix PTY checks add overflowing pane content: the selected
pane can scroll off screen, both bounds clamp, search keeps its editing cursor,
hover targets the scrolled row and keyboard navigation restores selection visibility.
The native ConPTY suite requires preserved selection, current filtered pane rows
and the editing cursor after each wheel direction. Its `pane` fixture query includes
five rows that all fit: the long pane name behind the `codex` agent also matches,
so the table shows its clipped pane-name context. Keyboard mode barriers prove each
no-op wheel report was processed even when ConPTY emits no unchanged paint.
Portable replay checks all current-table assertions in the mouse acceptance method,
including preserved selection across both wheel directions, filter reset and the
following no-op wheel step, then fresh-console opt-out and keyboard filtering.
A Rust UI regression exercises the wheel/filter/theme round trip and both keyboard
and Help-origin reset: the remembered `Claude` pane ID survives filtering and reset,
and wheel-down leaves it selected. The portable replay models stable selection
separately from the visible filter fallback; it does not verify native controls or
theme persistence. The historical `676c087` native Windows
preparation run recorded in the [0.3.0 receipts](releases.md#fresh-030-ci-preparation)
passed the earlier selection-changing wheel expectations, not this viewport-only
contract; that receipt does not establish native verification of the new behavior.
Long-query render checks await the exact visible query tail and editing cursor
in a complete frame within the original three-second deadline, retaining read-ahead
and rejecting intermediate query repaints. Each predicate parses only the latest
full repaint rather than repeatedly replaying the typing history, so fixture
parsing does not grow quadratically. The screen interpreter uses fixed ASCII cell
widths without Unicode-property lookups and builds per-cell color state only for
color assertions; cursor-only checks still interpret every complete draw and all
its rows. A deterministic 401-full-draw combining-query regression charges Unicode
lookup work against the unchanged three-second deadline, retaining the final `Z`,
exact query/cursor and read-ahead checks. This reproduces reader-budget exhaustion,
not the cause of the native Intel failure independently. Corrected native Intel
execution passed in the later 0.3.0 receipts, including the latest Intel run linked
above. The cases cover pane search, theme-preview
search and independent help search from Select and both theme views, including
ASCII, wide and combining query tails. Visible tail text does not prove ingestion
of the hidden query prefix; Rust regressions separately check full-query filtering.
All standalone search Esc timing checks, including Help search, observe complete
frames rather than treating any readable bytes as resolved input. A delayed
search repaint must retain its entire screen, query and editing cursor; navigation
must retain the query and selection with the cursor hidden. Help must also retain
its contents and return to its keys-navigation footer. The check rejects a
navigation frame whose first byte is received within the original 75-ms guard,
even if its cursor marker arrives later,
and requires a complete transition at 90–220 ms from the Esc write, without
resetting the deadline for intervening frames. Deterministic reader regressions
schedule delayed Search output, including fragmented ANSI and coalesced frames,
and reject early Select/Help navigation (including a 25-ms body with a
105-ms final marker byte) and invalid or missing transitions. The late Kitty reply
check still requires 150 ms without output: no repaint is expected there.
These are receive-time observations,
not internal-state timing or proof of the cause of any particular native macOS failure.

The undersized-popup Enter/Esc/q render cases sample `termios` once after
successful child exit. The shared `tests/terminal_restoration.py` rule also
applies to the keymap popup and missing-CLI raw-restoration checks: exact equality
passes on every platform. Only on Darwin, after a known raw-mode restoration to
a saved **canonical** state with `PENDIN` originally absent, an actual state
identical in every field except `actual.lflag == saved.lflag | termios.PENDIN`
also passes. This is semantic restoration, not bit-exact equality. Losing an
originally saved `PENDIN`, adding it to a saved noncanonical state or on another
platform, or changing any other flag, speed or control character still fails.
No observation is mutated and no input is read/discarded to make this rule pass.
On rejected differences the render cases report the changed
fields, full saved/active/post-exit attributes, platform and Python version, and
captured output including any immediately ready post-exit `stty` diagnostics.
The active snapshot is taken before sending the close key. Failure-output
collection neither waits nor retries restoration. On Darwin, the test reuses that
snapshot as `pre_close`, additionally samples attributes after the cursor-marker
frame reader returns, and reports the existing post-exit sample alongside macOS,
Darwin kernel and Python versions. SDK provenance is explicitly unknown. The
marker observation is receive-time evidence, not the instant the marker was
emitted or proof that `stty` restoration has completed; the reader also drains
output before returning. No input-queue query, input flush, retry or blanket
attribute mask is added. These observations do not reconstruct the scheduling
of the Intel installed-binary restoration failure in
[macOS run 39318351418](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/39318351418);
the controlled native evidence below addresses the kernel-generated flag instead.

For the separately reported Intel missing-CLI restoration failure in
[run 41124150532](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/41124150532)
at `c0ecbfe`, the macOS workflow now runs
`python3 tests/diagnose_darwin_terminal.py` before acceptance gates on both
architectures. It logs selected uname fields (excluding hostname), kernel
release/build/version, `sw_vers`, Python, and PATH-selected plus `/bin/stty`
paths, resolved paths, SHA256, optional Mach-O identity from `file` and embedded
build/version markers from `what` when available.
Hashes and binary identity do not establish an exact Apple source version.
Required command failures fail the diagnostic; optional `file`/`what` failures are
labelled unavailable. Commands have two-second deadlines, within a one-minute
workflow step. Non-Darwin execution explicitly skips only this diagnostic.

One fresh disposable PTY records saved attributes/`stty -g`, raw attributes and
attributes immediately after synchronous saved-state restoration using the
application's raw flags. There is no slave reader, input write, input flush,
retry or normalization; attribute differences are observations, not acceptance
results. The missing-CLI acceptance fixture separately logs Darwin attributes
before launch, after child exit and after its existing output drain to stderr,
before its unchanged mode assertions and shared restoration check. Raw state is
explicitly unobserved: no new wait/probe is inserted into that fixture. Its success message
now follows this check too. These diagnostics neither modify application
restoration nor replace any full or installed-byte PTY gate.

Native diagnostic evidence, documented 2026-11-02 from supplied
[run 41127939663](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/41127939663):

| Runner | macOS build | Darwin / reported XNU build |
| --- | --- | --- |
| ARM64, job `124311170243` | 15.8.2 / `24H232` | 24.6.0 / `11417.140.69.713.47` |
| Intel, job `124311170487` | 15.7.9 / `24G830` | 24.6.0 / `11417.140.69.711.44` |

Both selected `/bin/stty`, with `what` identifying `adv_cmds-235`. On each
no-reader/no-input disposable PTY, lflag was `1483` before raw mode, `65` in raw
mode, and `536872395` after saved-state restoration: only `PENDIN` (`0x20000000`)
was added to the saved state. These are observed kernel/binary build identities,
not independently established exact Apple source provenance. All four package
and all four installed-binary PTYs passed on each architecture in that run under
the earlier exact assertions; Intel subsequently failed artifact upload with
`ENOTFOUND`, so its overall job did not pass. Those intermittent acceptance
successes do not prove a fix. The approved change corrects the test contract,
not application restoration. Native confirmation of the new comparison subsequently
passed on both architectures in the `676c087` 0.3.0 gates linked above. It does not
establish live Herdr or physical-hardware certification.

The trickling-focus-reply startup test accepts only `BrokenPipe` or `NotConnected`
when its server writes after the peer disconnects: Darwin can report either
condition. Its original 800-ms process-exit bound, unsuccessful-exit and timeout
message checks, request identity and no-retry assertions remain unchanged. Native
verification of this startup expectation is separate from the completed restoration
observations above. Later `676c087` native gates passed the corrected restoration
comparison on both architectures; Linux tests and simulated Darwin diagnostics
alone are not that proof.

The popup helper and standalone render cases retain the parent's slave descriptor
until final output has been read, then close both descriptors. This avoids a last
slave close discarding unread output: Darwin's
[`ptsclose()`](https://github.com/apple-oss-distributions/xnu/blob/xnu-12377.1.9/bsd/kern/tty_dev.c#L325-L375)
calls [`ttyclose()`](https://github.com/apple-oss-distributions/xnu/blob/xnu-12377.1.9/bsd/kern/tty.c#L376-L465),
which flushes the input and output queues. Output is collected during the bounded
exit wait and then by the post-exit readiness drain, not EOF, while the parent
slave remains open. These regressions run on Linux too; the native macOS
verification below passed on both architectures, including the exit-output checks.

After the keymap popup child has exited, its final drain now checks readiness
with zero timeout until all queued chunks have been read, rather than waiting
for another 200-ms output gap. The exit wait still reads under its original
three-second deadline; interactive `drain()` calls still require 200 ms of quiet.
The terminal destructor flushes restore bytes and waits for `stty` before exit.
Darwin's [write path](https://github.com/apple-oss-distributions/xnu/blob/xnu-12377.1.9/bsd/kern/tty.c#L2540-L2643)
queues output synchronously; its [master read/readiness paths](https://github.com/apple-oss-distributions/xnu/blob/xnu-12377.1.9/bsd/kern/tty_dev.c#L622-L711)
consume/test that same queue (`ptcselect`, lines 807–866). Linux delivery uses queued
work, but [N_TTY readiness](https://codebrowser.dev/linux/linux/drivers/tty/n_tty.c.html#2433)
flushes pending delivery work before reporting no input (reference revision
`v6.19-rc8-185-g2687c848e578`, not an exact local-kernel source match).
Reader regressions force exit before collection, split queued output into small
reads, retain trailing diagnostics and the open parent slave, and reject missing
cursor/Kitty restoration or incorrect exit status. Delayed pre-exit output,
oversized repaints, stopped-child timeout/reaping and EOF/error handling remain
covered. Later `676c087` native macOS gates passed this zero-timeout drain on both
architectures; earlier historical results alone do not validate it.

Do not add `--input-protocol` to the complete keymap gate: it returns before
binding-policy, error-page, search, and long-binding checks. The hint gate checks
stable default/custom footers, grouping, and sanitized notices separately. For
theme-table preview it sends and awaits theme opening and Space separately,
asserting list and table content before checking footer stability.

<a id="macos-local-test-preparation-unverified"></a>

### macOS local verification

For preparation on both Apple Silicon and Intel Macs, use a native Rust/Cargo
toolchain with a system linker, Python 3.11+, a POSIX shell, and `stty` on `PATH`.
Run the command block above from the repository root on each architecture;
cross-compiling alone does not exercise native PTYs or sockets. Cargo may fetch
dependencies on a fresh machine; add `--locked --offline` to the Cargo test and
build commands for a network-free run with the locked dependencies already cached.

The harnesses require an existing, owned, writable `/tmp/opencode` directory.
Have the local operator provision it if absent; do not reuse another user's
directory. Keep this literal short path: tests also assert its spelling in
diagnostics. Do not replace it with a resolved alias or a longer system temporary
directory without checking both diagnostic assertions and Unix socket path limits.

The three Cargo PTY wrappers remain Linux-only, so `cargo test` on macOS does
**not** run them. Invoke all four Python commands explicitly, without
`--input-protocol`. The full-listen-queue reconnect test is Linux x86_64-only;
these commands do not provide equivalent coverage on macOS.

At `fa535ba414067bae6df59d6e4394d94149ee0f4b`,
[macOS run 39223794908](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/39223794908)
passed native Apple Silicon and Intel checks: formatting, Clippy, Cargo tests,
release build, and all four full PTY harnesses on each architecture. This includes
the harness assertions for `stty` size/raw-state/restoration, PTY reads and closure,
socket paths, and timing. The matching
[Linux run 39223794899](https://github.com/eisenhauer-dev/herdr-crossroads/actions/runs/39223794899)
also passed. The workflow selects `macos-15`/`macos-15-intel` and Rust 1.99.0;
these labels are not exact runner OS-build evidence, and exact OS builds and
Python versions are not recorded here. Record those details for future failures.

The user waived actual Mac Herdr live acceptance on 2026-10-19: **waived, not
passed**. Fake-host PTYs do not verify live popup, navigation, or focus behavior.
The later exact `6f91a3f` Linux and native Apple Silicon/Intel CI also passed all
four full PTYs per platform. These earlier results predate the new 0.2.0
distribution gates; [current three-platform CI and artifact verification](builds.md#current-020-three-platform-ci-evidence)
now cover packaging/provenance and isolated real-Herdr installation.
Released 0.2.0 targets macOS 15.0+ on both architectures, with explicit
`MACOSX_DEPLOYMENT_TARGET=15.0`; published 0.1.0 remains Linux-only. This approved
deployment minimum is not an exact OS-version test matrix or Windows evidence.
Automated installation/distribution is not waived: the new CI gate runs all four
full fake-host PTYs against the real-Herdr-installed binary, without a server or
popup. See [its verified scope and limits](installation.md#automated-release-installation-gate).
Actual Rosetta execution and general macOS compatibility remain unproven.
