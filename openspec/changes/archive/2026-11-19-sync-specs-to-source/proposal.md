# Proposal

## Why

The specs still describe the pre-E-hybrid UI (sidebar, single-line ID-led rows, modal popup) while `src/main.rs` ships a top tab bar, two-line rows with priority dot + urgency, and a split inspector. Several behavior clauses now directly contradict the code (quick-add section stamp, single-only delete, urgency inline, `↻`/`›`/magenta-`blocked` glyphs). Syncing specs to the code restores a trustworthy contract before further work.

## What Changes

- Rewrite row contract: two-line rows (L1 `bar·●prio·◉·desc … urgency`, L2 `id · due · project · tags · recur · blocked by <ids>`), no aligned columns; priority `●` always rendered; urgency inline + header label; recur as bare blue text (no `↻`); blocked trailer as red `blocked by <ids>`; completed rows as single `bar·✓·desc` with no ID/metadata; relation rows as compact `ID desc · due`.
- Replace sidebar contract with tab-bar contract: Inbox/Today/All + alphabetical project tabs, no `······` rule/tagline/UDA label, Search `/`-only and absent from tabs, `SEARCH n` pill in header, no wordmark, sync as `synced HH:MM` / `sync failed` / `not synced`.
- Correct quick-add: section-aware draft (inherits cursor section, writes `siapsection:` when set); pickers capped at 5, `1/2/3` priority shortcuts, magenta depends chip, Backspace parks recur on `no recurrence`, Due filter live-mirrors draft, tiebreak UUID, COMPLETED cap 10 by `end` desc.
- Correct popup/inspector: split pane + narrow overlay sharing one body; `Enter` in VIEW closes; `E` toasts `opened $EDITOR` only; `i` also enters EDIT; VIEW extras (`h/Left` focus list, `Tab` cycles views, `/` opens Search); due `no date` clear row; `esc` on note draft toasts `edits discarded`; annotate stays in annotating mode; `active`-without-timestamp shows `active`; `x` alias for note delete; `[`/`]` mode-exclusive.
- Correct operations: bulk delete (multi-select, one batch per id); footer `j/k move · i open · h close · a new · …` (drops `space select`); help keeps `Enter/i/→/h` inspector lines; keymap superset (`h/l`, arrows, `Tab`, `A/R/X`, `6-9`, `i/Enter/l/Right`); undo re-exports then jumps to first task; toast expiry 2.5s unchanged; cursor-follow on `d` is index-clamp in mock path.
- Correct theme: cursor `▎` cyan / selected `▌` blue; `✓` in `LINE`; no completed-green `#4af28a`; `[ ]` appears in popup annotation footer; `rule_line` + bordered panels exist; `TINT #16213c` vs `LINE #1e2742` naming + extra `PANEL #0d1424`.
- Fix wording nits: sync `HH:MM` (not `HH:MM:SS`); `P3` scenario header → `L`; Today tail omits `active` (open Today includes it).

## Capabilities

### New Capabilities

None — this change only resyncs existing contracts to shipped behavior.

### Modified Capabilities

- `task-list`: two-line rows, glyphs, sorting/tiebreak, quick-add section-awareness, COMPLETED cap/sort, blocked/recur/urgency rendering.
- `task-editor`: split inspector, Enter-close, $EDITOR toast, VIEW extras, due clear row, annotate stickiness, start `active`, relation-row shape.
- `task-operations`: bulk delete, footer/help text, keymap superset, undo jump-to-first, done cursor clamp.
- `task-sections`: quick-add section inheritance (rest unchanged).
- `task-views`: tab bar replaces sidebar, SEARCH pill, no wordmark, sync HH:MM, Search tab-less.
- `taskwarrior-backend`: bulk delete wording, undo cursor jump, quick-add section stamp, Today-tail active omission, P3→L header fix.
- `task-dependencies`: bulk/single delete wording alignment with backend.
- `ui-theme`: cursor/selection glyphs, missing green/`↻`, `[ ]` footer exception, rules/borders, TINT/LINE/PANEL naming.

## Impact

- Docs only (`openspec/specs/*` via deltas). No `src/` changes.
- `docs/main.md` already matches code; `docs/backend.md` needs no change.
- Unblocks future UI work from a false baseline.
