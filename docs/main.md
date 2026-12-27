# `main`

Source: `src/main.rs`

## Purpose

Single coherent TUI for siap: a left-sidebar task list with a split task inspector.
Covers `openspec/changes/siap-v2` and the E-hybrid redesign in
`mockups/E-hybrid.png`, adapted to the `ui-redesign/mockup.png` sidebar:
a slim `TASKS / <VIEW>` header with live totals, a left sidebar for navigation
(one row per view/project), single-line task-table rows (`ID TASK PROJECT
DUE URG`) with an inverted cursor, a single-line quick-add field, and a detail pane that
opens on `Enter`, with `e` jumping straight to the edit property menu. The list header stays fixed while the task rows scroll.
Search is a `/` mode rather than a sidebar row. Rounded boxes and hairlines --
not a row grid -- carry the structure.

## What it handles

- Views: Inbox (open tasks with no project), Today (overdue / due-today /
  active), All (all open), one project view per exact `project:` match,
  and one tag view per tag (`#tag`, open tasks carrying that tag).
  Tag views are flat urgency-sorted lists like All with no section
  headers; the COMPLETED tail stays and is filtered to the same tag.
  Search is a hotkey-only mode over every open + completed task; it never
  opens the inspector. Every key types into the query (there is no separate
  input mode), `Tab`/`Shift+Tab`/`↑`/`↓` move the results cursor, `Enter`
  jumps to the highlighted task's home view (its project view, or ALL when
  it has no project) with the cursor seated on that task, and `Esc` returns
  to the origin view. A query is split into words; every word must match,
  and each word's best field earns weighted quality: description (8) >
  project (4) > tags (2) > ID (1), with exact > prefix > word-start >
  substring > fuzzy inside a field. Results order by that score, then
  urgency descending and short ID; the completed tail ranks by the same
  score, then recency. A blank query keeps urgency order. Projects are
  derived from current tasks, sorted A–Z and rebuilt on every refresh; stale
  projects leave and an active project that disappears falls back to All.
  The launch view is Inbox with the list focused.
- Performance: `App` keeps a UUID -> task-index map (`task_index`) rebuilt
  whenever tasks are reloaded or their set changes, so `App::task` and all
  per-row lookups (blocked checks, table columns, sections, sidebar, relations)
  are O(1). Derived view state is computed once into a `FrameSnapshot`
  (open/completed/navigable rows, header totals, sidebar rows/counts, ACTIVE
  ids) cached in `snapshot_cache` and keyed by the tasks revision, view,
  search query, sections, collapsed set, projects, hide-empty flags, and
  local date; every 120ms frame and every header/list/footer/sidebar panel
  reuses that snapshot. Task mutations bump `tasks_rev` (or reindex after
  add/remove/reload/undo) and invalidate it. Project-view section ranks and
  lowercase section keys are precomputed once per candidate instead of inside
  the sort comparator.
- Sidebar: fixed 22-column rounded box starting with Inbox, Today, and All,
  a blank line then `PROJECTS` (A–Z with live counts), a blank line then
  `TAGS` (`#tag` with open-task counts, selectable like projects and
  views), plus an `ACTIVE` timer box pinned at the
  bottom (selected running task with its `#ID` at the far right,
  description wrapped across the remaining rows, and a due-countdown on
  the last row — `in X days, Y hrs` / `in X hrs, Y mins` /
  `in X mins, Y secs` / `in Y secs`, `Due now` within 30s after
  due, `-X …` when past; omitted when the task has no due date;
  red `#D32F2F` at 1d or less, yellow `#F57C00` above 1d but below 7d,
  green `#388E3C` beyond; `i/n` position; `Tab`/`Shift+Tab` cycle with
  wrap-around, no overflow row). Adding in a tag view inherits its tag when the draft carries
  none.
  The `PROJECTS` and `TAGS` headers are cursor stops themselves: `Enter`
  toggles a hide-empty filter per section, dropping rows whose
  open count is zero (completed-only projects and tags included). The
  choice persists to `siap.toml` (`hide_empty_projects` /
  `hide_empty_tags`) so it survives restarts; missing keys default to
  `false` (show all). The
  active view's row always stays visible, and each header keeps rendering
  with a right-aligned action label — `hide empty` while all rows show,
  `show all` while empty rows are hidden — so the filter's next effect and
  the way back off are always visible. The section name uses the same `INK`
  as the view rows (brightening with the cursor), while the action label
  stays `DIM` grey like a row count.
  The active view renders orange with a left bar; the sidebar cursor adds a
  tinted background. The nav box scrolls so the highlighted row stays visible
  when views, projects, and tags overflow, with a thin scrollbar (`┃` on
  `│`) in its own gutter whenever content overflows; its thumb reflects the
  viewport offset and returns to the top with the first row. Below 80
  columns the body shows only the focused pane: the sidebar when it owns
  the keys, else the task list.
- Header: one slim row plus the hairline beneath it. The left names the view
  (`TASKS / ALL`, project views uppercase their name, Search adds a count
  pill); the right pins `OPEN · DUE · ACTIVE · SYNC HH:MM` totals for the
  current view (sync failures turn yellow). No tabs live here anymore.
- Navigation: `h` focuses the sidebar from the list; `j/k` (or `↑`/`↓`)
  move the sidebar cursor with no wrap-around through views, the
  `PROJECTS` header, projects, the `TAGS` header, then tags. Landing on a
  view makes it current immediately while focus stays in the sidebar; the
  header stops leave the current view alone. `Enter` on a view returns
  focus to the list, while `Enter` on a section header toggles that
  section's filter and keeps focus; `l`/`→` returns focus to the list
  without toggling a header. `h`/`Esc` cancels back to the list.
  `Tab`/`Shift+Tab` cycle the ACTIVE box with wrap-around from the list,
  sidebar, or read-only inspector (ignored in add/search/EDIT inputs).
  `1`–`3` jump to Inbox / Today / All and `4`+ pick project rows (numbering
  stays stable even when a project row is filtered out). `/` opens Search
  from any view and `esc` leaves Search back to the view it came from (clearing
  the query first when needed). There is no `Tab` view switching and no `i`
  inspector toggle. Switching views clears the selection and
  parks the cursor on the first task. `→` opens a task exactly like
  `Enter`. The sidebar is reachable with the read-only inspector open too;
  EDIT takes the keys until it exits.
- Focus borders: the sidebar nav box and the task list brighten their rounded
  border to `INK2` when focused, matching the EDIT highlight; the unfocused
  pane and the sidebar ACTIVE box keep the `LINE` hairline. EDIT owns the
  keyboard, so both dim while editing. The add box and Search query live
  inside the list frame, so the list stays highlighted for both.
- List: single-line table (`ID TASK PROJECT DUE URG`) inside a plain rounded
  frame. A `<VIEW>` heading line sits above the quick-add box or the search
  box (never on the border, so the outline stays clean), with column labels
  fixed while rows scroll (cursor always visible, and the last row can sit
  at the very bottom so the scrollbar thumb reaches the end). The thumb
  tracks the viewport offset, so it advances only when the rows scroll.
  At 130 columns or below with the inspector open side by side, the list
  hides `PROJECT`, `DUE`, and `URG` so the description stays readable;
  single-pane fallbacks keep the full columns.
  Each row carries a left marker (mint `▶` while active, else a priority bar
  in `H` red / `M` yellow / `L` dim), a right-aligned ID, the description
  with high-contrast inline suffixes (cyan `#tags`, blue `↻ recur`), the project in its
  stable palette color (`—` when empty, column hidden inside its own project
  view), a shorthand due (`12D OVR` overdue red, `TODAY` orange, `TMRW`,
  weekday, `HH·MM` for today with a time, `MM·DD` beyond a week, `—` when
  absent), and one-decimal urgency (orange at 15.0+, dim below). Task rows
  are dense with no gaps between them; one blank line sits above each
  section header (and above the `COMPLETED` rule) so groups read apart. The cursor
  row inverts (light background) with the marker kept as a solid hue stripe
  on the left; multi-select keeps the tint background.
  An empty view shows one shared dim hint (`Nothing due. Enjoy the quiet`),
  indented to the ID column with one blank line below the column labels.
  A `01 / 19` position sits at the frame's bottom-right, and a thin scrollbar
  (`┃` on `│`) fills the reserved gutter column whenever content overflows.
  Short IDs survive in
  Search matching, the inspector `id` row, and relations. Blocked descriptions
  stay dimmed; relations live in the inspector. Long values truncate with `…`.
- Sections: still one invisible UDA (`uda.siapsection`), derived from task
  values plus names added in this run. Project views render unsectioned tasks
  as a flat urgency-desc list, then each registry section with its count and
  `▾`/`▸` collapse arrow; Search, Inbox, Today, and All stay flat. Section
  headers are cursor stops. `a` on a section header (or a task inside it)
  starts the add box with that section prefilled so the committed task lands
  there; elsewhere the draft stays unsectioned. `m` moves the cursor task — or,
  with a selection (`space`/`v`), every selected task, each from its own
  section — to the next section,
  then to no section, then wraps (`... Last → no section → First`); `m` never
  changes projects;
  `A`/`R`/`X` open the inline footer prompt to add, rename, or
  remove empty named sections. Flat views refuse section actions with a hint.
- Completed tail: a hairline rule and a `COMPLETED n` header at the bottom of
  every view, with dim struck-through single-line rows carrying `✓` in the
  same table columns. The header is a cursor stop and collapses/expands; `d` toggles
  done/undone and the cursor follows into or out of the tail. Collapsing the
  header persists to `siap.toml` (`hide_completed`, default `true` so the
  tail starts hidden). The tail is
  capped at 10 recent completions (in Search, the 10 best-ranked matches);
  the backend fetches only the latest 10 by `end` desc.
- Quick-add: an outlined capture box with no fill (`a`) expands into the
  same rounded boundary: description, attribute chips (`[+ more] # tags ~ due`
  plus `* recur` one space after due, with project/priority/depends chips
  only when set), focused picker input,
  and suggestion list all inside the outline on black, TINT only on the
  focused row and the hot suggestion (the input line itself stays black so
  only one highlight shows besides the focused row; rows are fitted/padded
  to the inner width so long chips can never push the right border off-screen).
  While the box is open the list cursor highlight hides so the terminal caret
  in the box is the only cursor. Description keeps
  chips, a focused picker input, and a suggestion list. Description keeps
  immediate focus; `←`/`→` move its caret and `Backspace`/`Delete` edit around
  it. `#` tags / `~` due / `@` project / `!` priority / `&` depends / `*` recur
  / `+ more` jump to pickers; trigger chars stay reserved mid-description.
  `↑`/`↓`/`Tab` move pickers (and `j`/`k` in fixed lists) so typing `j`/`k`
  still works in text filters. `Shift+Tab` moves backward, `Backspace` on an
  empty filter removes that attribute, unset chips stay grey while set chips
  take their semantic color, and examples are shared with the inspector.
  Typed description and filter inputs scroll horizontally so long text keeps
  the caret on-screen instead of overflowing the box.
  Enter commits one task and stays open; `esc` leaves.
- Search box: the same rounded `╭─╮` / `│ │` / `╰─╯` boundary in `LINE` on
  black as the collapsed quick-add box, with no icon and no right hint.
  Empty shows the dim `Type to search…` placeholder; a typed query renders
  bright and scrolls horizontally to keep the caret on-screen.
- Inspector: `Enter`/`→` on a task opens a read-only split pane on the
  right (fixed 54 columns with a 2-column gutter matching the sidebar gap); `esc`/`Enter` close
  it (`q` always quits the app instead). Search never opens it: `Enter` there jumps to the task instead.
  Below `THREE_PANE_MIN_WIDTH` (112: sidebar + list + inspector) the body
  shows only the focused pane: the sidebar when it owns the keys, else
  the inspector, which only ever overwrites the list. The
  inspector never takes keys in VIEW: the list and sidebar keep the cursor,
  `j`/`k` move rows and the preview follows (holding its row over headers
  including COMPLETED and re-seating when the cursor returns to a task).
  An empty view (no task rows at all) hides the preview but keeps the
  inspector enabled, so returning to a view with tasks reopens it on the
  cursor task without pressing `Enter` again. Switching views, and every list hotkey (`space`, `s`, `d`, `u`, `D`, `m`, `v`, `r`,
  `A`/`R`/`X`, `1`–`9`, `/`, `?`) works there. `h` focuses the sidebar even
  with the inspector open. The border stays `LINE` in VIEW and brightens to
  `INK2` in EDIT; the frame carries `TASK · VIEW` / `TASK · EDIT`. `VIEW`
  shows the mockup layout: an `ID 03 · PENDING` line in a single grey tone
  with a blank line above and below the wrapped bold description, a
  display-only `#tag` line, a pill row (`PRI H` filled orange always,
  `{n}D OVERDUE` orange only when overdue, project name grey only when set),
  an `URGENCY` block (`21.1 / {max}` plus a bar scaled to the hottest
  urgency across all tasks, orange fill on a `LINE` track), compact `DUE`
  (`YYYY-MM-DD`, orange when set) / `DEPENDS` / `RECUR` rows, a read-only
  `ANNOTATIONS · n` list with long notes wrapped over multiple lines (indented continuations) so overflowed text stays readable, then `BLOCKED BY · n` / `BLOCKS · n` relations
  behind a divider, with dim counted labels matching the other headers as
  compact single rows (`ID  desc · due` only, empty due shows just
  `ID  desc`, shared ID width and padded desc so both sections align,
  truncated with `…`, never wrapping). VIEW has no field cursor, so nothing
  brightens or moves on `j`/`k`; the old grey read-only block (`id`,
  `status`, `urgency`, `start`) is not part of the edit menu either.
- Inspector editing: `e` jumps straight into EDIT from the list (no VIEW
  step needed). EDIT is a property menu with
  description, project, due, priority, tags, depends, recur, and an
  annotations row; id/status/urgency/start and dependency relations stay out.
  `j`/`k` and `↑`/`↓` highlight properties; `Enter` opens the highlighted
  value (or the annotation notes); `Enter` again saves that property and
  returns to the menu; `Esc` discards the value and returns to the menu; `Esc`
  on the menu returns to VIEW. Typed values land at the text caret (`←`/`→`
  move it, `Backspace`/`Delete` edit around it, long text scrolls to keep the
  caret visible); empty text fields show a grey shared example that vanishes
  on input. Saves validate the non-empty description, recur-needs-due, known
  dependency IDs, self-links, and cycles; failures toast and stay in the value
  editor. `depends` shows open same-project tasks; `Backspace` removes the
  last draft link and `Enter` saves the reduced set, while a highlighted
  candidate is appended before saving. `recur` clears via `Backspace` or by
  picking `no recurrence` directly. Clearing recurrence on a generated occurrence
  keeps that task and every earlier pending occurrence (same UUIDs), makes
  each a one-off, and deletes the hidden recurring template plus every later
  pending occurrence; `recur`/`parent` are stripped from each kept task,
  while completed history is untouched. The annotations row opens a note
  sub-mode: `j`/`k` select, `a` starts a draft (Enter adds, `esc` cancels),
  `D`/`x` removes the selected note, and `Esc` returns to the property menu.
- Footer: a bare `LINE` rule then short `·`-separated key hints in the mockup
  font style (same layout as before: leading key chord in bright bold, action
  uppercased in dim, e.g. `j/k MOVE · ENTER OPEN`). No mode pill. A toast,
  selection count, delete confirmation, or section prompt
  temporarily replaces the hints (rendered literally, never restyled); the cursor position
  (`NN / NN`, zero-padded to match the mockup) sits
  at the right when the cursor is on an open task. The section prompt types
  directly on the status row with a real terminal caret, scrolling long names
  to keep the caret visible. Search input scrolls the same way.
- Operations: `s` start/stop, `d` done/undone toggle, `D` delete behind a
  `y/n` confirm, `space` toggle selection, `v` VISUAL range with bulk
  `D/m/d`, `u`/`Ctrl+z` single-level undo of the whole last action (see below), `e` edit directly, `m` section cycle (including no section), `A`/`R`/`X`
  section prompts, `r` manual refresh, `/` Search, `?` grouped help (`/` then `q` quit; its Sections group lists `A`/`R`/`X`, mirrored by `--help`), `q` quit (only quits, never closes other surfaces).
- Backend reads/writes cover: the open-status export
  (`backend::pending_args`, OR-ing pending/active/waiting since `+PENDING`
  alone misses future `wait:` tasks) and the bounded completed tail
  (`backend::completed_args`: `+COMPLETED` with an `end-` report and
  `limit:10`, so lifetime history is not exported/parsed in full; the CLI
  still returns full JSON for the selected 10), section-UDA bootstrap with
  `rc.confirmation=off`, quick-add through `task add`, inspector saves through
  `task <uuid> modify`, `start`/`stop`/`done`/`modify status:pending`/`undo`/
  `delete`, annotation `annotate`/`denotate`, depends add/remove, and section
  moves/renames. Clearing recurrence on an occurrence detects the hidden
  template and the earlier/later pending occurrences: earlier ones are
  detached with `task <uuid> edit`, the template and later ones are deleted
  with `rc.recurrence.confirmation=no`, and the edited task is detached
  last. Every successful write re-exports immediately and holds the cursor
  by `uuid` (`App::reload_from_backend` / `backend_commit`), then queues
  `task sync` on a background thread (`App::request_sync` / `poll_sync`) so
  the UI never waits on the network. When the sync finishes the list
  re-exports again and the header records `SYNC HH:MM`; a failed sync still
  re-exports, keeps the local write, toasts `<ok> · sync failed: <err>`, and
  marks the header `SYNC FAILED`. Background sync is bounded by
  `backend::SYNC_TIMEOUT` (30s): a hung sync server is killed and reaped on
  the worker thread and arrives in `poll_sync` as an ordinary failure
  (`sync timed out after 30s`), so `sync_rx` clears, the list re-exports,
  the header marks failure, and any queued follow-up runs — the UI never
  blocks on the network. Syncs never overlap: a write during an
  in-flight sync queues one follow-up. A failed write toasts: when nothing
  landed, list, selection, and cursor are preserved; when earlier commands
  of the same batch/action already landed, the list is re-exported
  (`refresh_after_failed_write`, cursor/selection held by `uuid`) so the UI
  shows the partial result instead of going stale, the failure toast
  survives, and the header marks `SYNC FAILED` with a queued sync.
  Undo counts the successful backend write commands of the last action
  (`undo_steps`, reset by each action's `push_undo`; reads, syncs, failed
  commands, and read-only refreshes never count) and runs
  `task rc.confirmation=no undo` that many times, so a bulk done/delete/
  retag, section move, or multi-step popup save (modify + depends, plus
  recurrence detach/delete steps) reverts as a whole. Undoing a failed
  partial action reverts exactly the writes that landed; a partial undo
  keeps the remaining steps undoable. An action that wrote nothing (e.g.
  a validation-rejected save) undoes nothing instead of draining
  Taskwarrior's undo stack. Mock mode keeps the snapshot undo.

## What it does not handle

- No mouse input; the task rows scroll under a thin scrollbar thumb, but
  there is no mouse control.
- No file watcher; refresh is launch, after-write, the manual `r` key, plus
  a periodic in-loop tick: every `SIAP_SYNC_INTERVAL` seconds (default 60s,
  `0` disables) with no key pending the loop queues `task sync`
  (`should_sync_tick` / `App::auto_sync_due` / `auto_sync_tick`), and the
  write path resets the timer. `task sync` itself runs on one background
  thread at a time (bounded by `backend::SYNC_TIMEOUT`, 30s); a tick during
  an in-flight sync is skipped because that
  sync already re-exports on completion.
- No `status` editing; that field stays read-only.
- Display prefs persist: `hide_empty_projects`, `hide_empty_tags`, and
  `hide_completed` live flat in `siap.toml` and are rewritten on every
  related UI toggle (missing keys default to `false`, `false`, `true`).
- Every launch checks `themes/example.toml` and recreates it from the built-in
  Tokyo Night reference when missing (`theme::ensure_example_template`), so a
  deleted template returns after an update; existing files are never overwritten.
- No configurable keymap. The palette is configurable (see `docs/theme.md`):
  themes live in `~/.config/siap/themes/<name>.toml` (`$XDG_CONFIG_HOME` honored),
  selected via `SIAP_THEME` then the `theme` key in `~/.config/siap/siap.toml`,
  else the built-in Tokyo Night; missing or broken themes fall back with a toast.
- No project management screens beyond opening a project tab; project
  renames and deletions live in taskwarrior.

## Dependencies

- `ratatui` — layout, widgets, rounded borders, terminal cursor placement, and
  `TestBackend` smoke tests.
- `crossterm` — raw mode, alternate screen, and key events.
- `chrono` — local-day due labels and relative `start` ages.
- `serde_json` — parse `task export` JSON in the live tests.
- `nucleo-matcher` — fuzzy scoring passed to `search`.
- `search` (`src/search.rs`) — field-weighted Search ranking
  (`search::Query::parse` / `Query::score`; `search_doc` builds its `Doc`).
- `backend` (`src/backend.rs`) — `task` subprocess (`pending_args`,
  `completed_args`, `export_pending`, `export_completed`, `sync_args` for
  auto-sync, timeout-bounded `run_write_with_env_timeout` / `SYNC_TIMEOUT` for
  the background sync worker, `run_write` with stderr capture,
  `ensure_section_uda`).
- `theme` (`src/theme.rs`) — palette loading/selection (`themes/<name>.toml`,
  `SIAP_THEME` → `siap.toml` → built-in, `(Theme, Option<warning>)` fallback)
  and per-launch seeding of `themes/example.toml`.
- `std::io`, `std::time` — terminal setup, event loop, toast expiry. A panic
  hook (`install_panic_hook`, installed in `run` around `enter_tui`) restores
  the terminal (raw mode off, alternate screen left, cursor shown) before the
  default handler runs; an atomic `TUI_ACTIVE` flag set by `enter_tui` /
  cleared by `leave_tui` keeps normal exit from double-restoring.
- `wrap_text` — Unicode-safe inspector word wrap: long words chunk by
  `char`, never by a byte index derived from a char count, so multibyte and
  combining characters cannot panic mid-character; width clamps to ≥1.
- `std::collections` — `HashSet` for multi-select/collapsed sections,
  `HashMap` for project colors and the UUID task index.
- `std::cell` — persisted list/sidebar scroll offsets and the `RefCell`
  snapshot cache; `std::rc::Rc` shares the cached `FrameSnapshot` per frame.
- `std::sync::mpsc`, `std::thread` — the background `task sync` worker and
  result channel.

## Public API

Binary crate, so there is no library API. The extension points are:

```rust
fn render(f: &mut ratatui::Frame, app: &App);
fn render_header(f: &mut ratatui::Frame, area: Rect, app: &App, snapshot: &FrameSnapshot);
fn render_sidebar(f: &mut ratatui::Frame, area: Rect, app: &App, snapshot: &FrameSnapshot);
fn render_footer(f: &mut ratatui::Frame, area: Rect, app: &App, snapshot: &FrameSnapshot);
fn footer_key_spans(hint: &str, key_fg: Color, rest_fg: Color) -> Vec<Span<'static>>;
fn render_list(f: &mut ratatui::Frame, area: Rect, app: &App, snapshot: &FrameSnapshot, compact: bool);
fn render_not_enough_space(f: &mut ratatui::Frame, area: Rect, app: &App);
fn render_inspector(f: &mut ratatui::Frame, area: Rect, p: &Popup, app: &App);
fn render_inspector_view_body(f: &mut ratatui::Frame, area: Rect, p: &Popup, app: &App);
fn render_inspector_edit_body(f: &mut ratatui::Frame, area: Rect, p: &Popup, app: &App);
fn render_popup(f: &mut ratatui::Frame, area: Rect, p: &Popup, app: &App);
fn render_help(f: &mut ratatui::Frame, area: Rect, theme: &Theme);
fn popup_key(app: &mut App, code: KeyCode, mods: KeyModifiers);
fn add_key(app: &mut App, code: KeyCode, mods: KeyModifiers);
fn search_key(app: &mut App, code: KeyCode, mods: KeyModifiers) -> bool;
fn route_key(app: &mut App, code: KeyCode) -> bool;
fn tasks_from_export(json: &str, now: DateTime<Local>) -> Result<Vec<Task>, String>;
fn merge_exports(pending_json: &str, completed_json: &str, now: DateTime<Local>) -> Result<Vec<Task>, String>;
fn format_due_label(raw: Option<&str>, now: DateTime<Local>) -> String;
fn search_doc(t: &Task) -> search::Doc<'_>;
```

- `render` takes one cached `FrameSnapshot` from `App::snapshot()` and passes
  it to the header/list/footer/sidebar so no panel recomputes rows or stats.
  It draws one frame: slim header, body, footer, then the help overlay. Below
  `MIN_WIDTH` x `MIN_HEIGHT` (30x14) it draws the centered
  `render_not_enough_space` error instead. With no popup the body is
  sidebar + list at 80+ columns, else only the focused pane; with a popup
  it is all three at `THREE_PANE_MIN_WIDTH` (112)+, else the sidebar when
  focused, else the inspector alone (VIEW follows the list cursor, EDIT
  owns the keys).
- `render_sidebar` draws the nav box plus the ACTIVE timer box
  (`active_tasks_sorted` + `format_active_countdown` / `countdown_color` /
  `wrap_active_desc` + `cycle_active` with `active_idx`); tag rows are selectable and filter the list, and the
  PROJECTS/TAGS headers render as toggle rows whose right-hand
  `hide empty` / `show all` label names the next `Enter` action.
- `render_inspector` is the split pane; `render_popup` is the narrow-terminal
  full-body overlay. Both share `render_inspector_body`, which delegates
  `VIEW` to `render_inspector_view_body` and `EDIT` to
  `render_inspector_edit_body` (the property menu).
- `switch_to_view`, `switch_view`, `open_search`, `leave_search`, and
  `navigate_search_selection` own view changes (`cycle_view`/`tab_views` stay
  as test-only helpers with no hotkey); `follow_cursor_with_popup` re-seats a
  clean VIEW preview on the cursor task, hiding it over empty views while
  `App::inspector_open` stays true so the next view with tasks reopens it;
  `sidebar_rows` is the sidebar order
  (Inbox, Today, All, the PROJECTS header, visible projects A–Z, the TAGS
  header, visible tags A–Z, never Search), built inside the snapshot with
  one-pass `SidebarCounts` applying the persisted `hide_empty_projects` /
  `hide_empty_tags` filters and the active view exempt;
  `focus_sidebar`, `move_sidebar` (live preview: the view
  follows the cursor only on view rows, focus stays), and
  `activate_sidebar_idx` (a view returns focus to the list; a header toggles
  its filter and keeps focus) own the sidebar cursor, and
  `cycle_active`/`clamp_active_idx` own the ACTIVE selection.
  `open_edit_directly` jumps from the list straight into EDIT.
- `reload_from_backend` runs the pending export and the bounded completed
  export (`backend::completed_args`; `merge_exports` parses both fully,
  defensively sorts completed tasks by `end` desc with missing `end` last,
  caps at 10, and preserves `depends` — malformed/truncated JSON returns
  `refresh failed: …`, `false`, and leaves tasks/cursor/sections untouched;
  valid `[]` still clears) and holds
  the cursor by `uuid`; `refresh_from_backend` wraps it for launch/manual
  refresh and records the header state. `commit_refresh` / `refresh_after_failed_write` reload after
  a write, and `request_sync` / `poll_sync` / `apply_sync_result` own the
  bounded background `task sync` (`spawn_sync` runs it through
  `backend::run_write_with_env_timeout` with `SYNC_TIMEOUT`; a timeout is
  an ordinary failure result, and `poll_sync`'s existing path clears the
  slot and drains the queued follow-up; test builds run it synchronously
  through `run_sync` so stubbed outcomes stay deterministic).
- `popup_key` owns EDIT's three sub-states (property highlight, value
  editing, annotation notes/draft); VIEW keys never reach it because the
  event loop routes the list/sidebar instead. `add_key` owns the quick-add
  pickers; `search_key` owns the always-focused Search query (typing,
  caret moves, `Tab`/`Shift+Tab`/`↑`/`↓` navigation, `Enter` jump, `Esc`
  return); `route_key` owns the
  section prompt.
- `search_doc` adapts `Task` to `search::Doc`; the snapshot's open/completed
  rows and `SidebarCounts` (computed by `compute_open_rows` /
  `compute_completed_rows` / `SidebarCounts::compute`) use `search::Query`,
  and Search results sort by score, then urgency descending and short ID.
  Test helpers `open_rows` / `completed_rows` read the same snapshot.
  `task()` indexes through `task_index`; `reindex_tasks()` rebuilds the map
  after reload/add/remove/undo while `tasks_changed()` bumps `tasks_rev`
  after in-place field edits, invalidating the snapshot cache.
- `task_row` and `completed_row` build the single-line table rows
  (`ID TASK PROJECT DUE URG` via `table_columns`/`table_marker`/`pad_cell`);
  `due_short_text`/`format_due_short`/`legacy_due_short` own the shorthand due
  labels (`due_short_color` owns the red/orange/dim mapping) and
  `urgency_short` the one-decimal urgency; `due_span` still owns the friendly
  colored due used by the inspector `rel_row` compact
  `ID  desc · due` lines for both `BLOCKED BY` and `BLOCKS`.
- `visible_input` scrolls every typed input (add description/filter, Search
  query, inspector title/fields, annotation draft, section prompt) so the
  caret stays on-screen; `cursor_section` resolves the section under the
  cursor for section-aware quick-add.
- `render_list` renders the plain rounded frame with an internal `<VIEW>`
  heading line, a fixed add/search field plus column labels and a
  bottom position, and a separate stateful task table whose `ListState`
  offset follows the cursor, with a `Scrollbar` in the reserved gutter when
  content overflows (the last row can sit at the very bottom so the thumb
  reaches the end; the thumb reflects the viewport offset, so it moves only
  when the rows scroll). At or below `COMPACT_LIST_MAX_WIDTH` (130) with the
  inspector open side by side, `table_columns`/`task_row`/`completed_row`
  hide `PROJECT`, `DUE`, and `URG`. `render_sidebar_nav` does the same for the nav box.
  Toggling a collapsed section clamps the cursor so scrolling resumes.
  The offset lives in `App::list_offset` (`Cell<usize>`) so scrolling stays
  smooth between frames while the header remains still.
- `smoke` tests cover the load-bearing mechanics against the real `task`
  binary in temp `TASKDATA` dirs: start/stop/done with cursor held by uuid,
  quick-add persistence, popup edit save, section-move persistence, depends
  blocking, recurrence clearing, Inbox/project view isolation, failed-sync
  keep-local behaviour, the capped completed tail, and backend undo
  (single, bulk, and partial-failure reload + prefix undo) — plus
  pure section-registry ordering, add-box caret placement, and multibyte
  `wrap_text` chunking. The suite is capped at 17 tests (hard limit 20 —
  see `CLAUDE.md`).

## Example

```sh
cargo run               # the UI (live taskwarrior reads; `r` refreshes)
cargo run -- --help     # keys
cargo run -- --version  # app version (`<name> <version>` from `Cargo.toml`)
cargo test              # 16 tests: live-backend mechanics + search/theme units (see CLAUDE.md)
```
