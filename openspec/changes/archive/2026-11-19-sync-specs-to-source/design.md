# Design

## Context

See `proposal.md` for motivation. Current state: `src/main.rs` ships the E-hybrid UI (tab bar `render_header`, two-line `task_row`/`completed_row`, split `render_inspector` + narrow `render_popup` sharing `render_inspector_body`); specs in `openspec/specs/*` still describe sidebar, single-line ID-led rows, and modal popup. This change edits specs only.

## Goals / Non-Goals

**Goals:**
- Make every modified capability read true against shipped code, including minor nits (sync `HH:MM`, `L` header, Today-tail `active`, `TINT`/`LINE`/`PANEL` naming).
- Keep delta scope to wording; no behavior change.

**Non-Goals:**
- No `src/` edits, no visual redesign, no new keymap.
- No `docs/` rewrite (`docs/main.md` already matches code).

## Decisions

- **Docs-only sync over code rollback:** specs follow the implementation because the tab bar, two-line rows, bulk delete, and section-aware add are intentional shipped behavior. Alternative (revert code to specs) rejected — would discard E-hybrid work.
- **One delta per touched capability (8 files):** keeps `openspec archive` mapping clean. Alternative (single catch-all delta) rejected — breaks capability ownership.
- **Full-block MODIFIED copies:** copy entire requirement blocks to preserve scenario IDs at archive time, even for one-line fixes (e.g. `HH:MM`, `L` header).
- **Keep contradictions explicit:** bulk delete, urgency inline, `siapsection` inheritance, `Enter`-closes, `$EDITOR` toast-only are stated plainly so reviewers see the old text is superseded.

## Risks / Trade-offs

- [Stale line numbers in references] → Mitigation: specs avoid code line numbers; reviewers verify against current `src/main.rs` / `src/backend.rs`.
- [Future UI tweak re-drifts specs] → Mitigation: tasks include a `cargo test` + `openspec validate` gate; process note to update specs with code.
- [Help/footer text reworded later] → Mitigation: deltas quote exact shipped strings so a later copy change is a visible diff.

## Migration Plan

- Land deltas, run `openspec validate`, then `openspec archive` (or sync) to update `openspec/specs/*`. No deployment, no rollback needed (no runtime change).

## Open Questions

None — all behaviors verified against source in the drift audit.
