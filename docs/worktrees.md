# Linked workspaces and filtering

Crossroads displays panes from the Herdr snapshot, excluding its own pane when
that pane ID is supplied. It orders workspace and tab blocks by their numbers
and preserves snapshot pane order within each tab.

## Worktree context

Best-effort `worktree list --workspace <id>` lookups annotate open linked
workspaces as `↳ label (branch)`, or `↳ label` when no nonempty branch is supplied.
Linked workspace blocks follow their source workspace when it is present in the
rows; tab and pane order within those blocks is unchanged. Failed or unusable
worktree lookups do not prevent the pane table from opening.

The arrow marks a linked workspace, not a separate selectable parent row. The
table shows workspace and tab context on the first displayed row of each block,
including when filtering hides earlier rows. Matching characters in displayed
fields are underlined; narrow columns can clip labels and branch text.

In Panes, an italic `Branch: …` line appears directly below the highlighted
pane when the existing worktree lookup identifies a single attached branch
for its workspace. Both the label and the branch name are italicized. The line
moves with the highlight and is part of the same pane's click target.
Unknown, detached, or conflicting branch data produces no detail line. Panes
also omits the detail if known repository keys disagree between the workspace
snapshot and worktree-list responses with a matching open-workspace entry, or
between those matching lookups. A response that only names the workspace as
its source does not count for `Branch:`. Missing keys alone do not suppress an
otherwise consistent branch. Moving the highlight does not run new Herdr or
Git lookups.

## Filtering and selection

- An empty query keeps the complete annotated row order.
- Matching is case-insensitive subsequence matching within a single workspace,
  tab, pane, or agent field. A query cannot span separate fields.
- Workspace matching uses the annotated display label, including its arrow and
  branch text. There is no separate raw branch-metadata search field. For example,
  `feature/demo` and `FTR/DM` both match `↳ Same (feature/demo)`.
- Filtering never adds pane matches or reorders them. If linked panes match but
  all panes in their verified source workspace are filtered out, Panes shows
  a nonselectable `Source: …` heading above the first displayed child in each
  uninterrupted group, including when the viewport starts partway through a
  group. If multiple verified hidden sources would have identical headings at
  the current width, Crossroads adds workspace numbers (`[#N]`) to distinguish
  them. Headings omit trailing whitespace and trailing
  zero-width non-joiners and joiners (U+200C/U+200D), standalone invisible
  formatting characters, standalone variation selectors or selectors attached
  to whitespace, and the combining grapheme joiner (U+034F). They also
  omit text and emoji presentation selectors after ASCII characters other than
  digits, `#`, and `*`. They preserve emoji sequences and selectors attached to
   visible non-ASCII bases. If nothing remains of a label, or clipping would
   leave none of the label visible, the heading uses the numbered fallback.
   This appears as `Source: [#N]` for an empty label when there is room; a literal
   title that collides with the fallback also gets its own workspace-number
   suffix. Heading comparison treats
  canonically equivalent spellings and ordinary versus no-break spaces as
  equal. The labels used for search do not change.
  The heading shortens the label before the number. If the full suffix does
  not fit, it shows just the number, which may itself be shortened when the
   heading is too narrow for all its digits. If numbered headings still
   collide, only those headings can use compact aliases (`~N`). Crossroads
   uses trailing workspace-number digits as a starting point and tries the
   next unused alias that fits, wrapping to zero if needed. If no alias is
   available, it keeps the numbered heading. Aliases are deterministic for
   the same hidden sources, not full workspace numbers.
   Below 12 columns the plaintext table is not shown. The heading is omitted
   when the source already matches or cannot be identified unambiguously,
   including when known repository keys disagree for the linked workspace or
   its proposed source, or worktree-list evidence for the proposed source is
   duplicate or prunable.
  The `Source:` check also includes repository keys from successful
  worktree-list responses that explicitly name the proposed source workspace,
   even if their lists omit it or are empty. Rejecting a proposed source does
   not change the linked pane's branch details or Agents metadata. Where filtered
  results show source context, a full-width divider separates linked
  workspaces whose source is unknown rather than placing them under another
  workspace's heading. The linked labels keep their arrow and branch annotation.
- Selection remembers a pane ID. When that pane is hidden, rendering and focus
  confirmation use the first visible pane without replacing the remembered ID.
  Clearing the query restores that pane as the candidate if it still exists.
   Navigation instead updates the remembered ID to a visible pane.
- Pane, tab and workspace movement wraps in both directions through only visible
  rows/blocks, preserving their annotated topology order. Tab/workspace jumps
  land on the first visible pane of the adjacent block, skipping headings and
  wrapping past hidden workspace blocks. Navigation does not focus a pane; a
  single visible pane stays selected, and a single block remains the target
  with jumps selecting its first visible pane.
- No matches displays `No matching panes`, with no selected row or focus
  candidate. Confirming in Panes does not close or focus a pane in that state.

See [keymaps](keymaps.md) for search and navigation controls, and
[architecture](architecture.md) for snapshot and reconnect behavior. These rules
are implemented in [topology](../src/topology.rs),
[selection](../src/selection.rs), [search](../src/search.rs), and the
[table renderer](../src/presentation/table.rs), with characterization coverage
in [topology tests](../tests/unit/topology.rs).
