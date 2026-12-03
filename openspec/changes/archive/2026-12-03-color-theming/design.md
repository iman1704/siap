# Design

## Context

See `proposal.md` for motivation. Current state: `src/main.rs` hardcodes ~16 palette roles as `Color::Rgb` consts (`BG`, `PANEL`, `TINT`, `LINE`, `INK`, `BRIGHT`, `INK2`, `DIM`, `BLUE`, `CYAN`, `MINT`, `RED`, `YELLOW`, `ORANGE`, `MAGENTA`) plus `PROJECT_PALETTE` order and stable-hash project assignment. `docs/main.md` states "No configurable theme or keymap". There is no config-file parsing today; only `SIAP_SYNC_INTERVAL` env is read. No `toml`/`serde` derive dependency exists yet (`serde_json` only). See `specs/ui-theme/spec.md` in this change for the behavioral contract.

## Goals / Non-Goals

**Goals:**
- Resolve one active theme at launch from `SIAP_THEME` → `siap.toml` → built-in default, and render the whole TUI from it.
- Keep every role semantic stable so recoloring never changes layout, glyphs, or hierarchy.
- Degrade gracefully: any theme failure still starts the app on Tokyo Night with an explanatory toast.

**Non-Goals:**
- No live theme reload or in-app theme picker/switcher in this change (restart to switch).
- No per-view, per-project, or user-defined custom roles — only the 16 fixed roles plus palette order.
- No theme validation CLI (`--check-theme`) and no keymap/config beyond the single `theme` key.

## Decisions

**New `src/theme.rs` module owning a runtime `Theme` struct.**
Each role becomes a field (`background`, `panel`, `line`, `tint`, `ink`, `bright`, `ink2`, `dim`, `blue`, `cyan`, `mint`, `red`, `yellow`, `orange`, `magenta`) plus `project_palette: [Role; 6]`. A `Theme::tokyo_night()` constructor holds today's hardcoded hex values as the single source of the default. Rationale: isolates parsing from rendering and gives unit tests a dependency-free target. Alternative (threading 16 loose params through render fns) was rejected as noisy and error-prone.

**Render functions take `&Theme` instead of using consts.**
`App` owns one `Theme` (loaded at startup); `build_project_colors` takes the theme's palette order. Call-site churn is mechanical (const → field). Alternative (global static theme) was rejected: it complicates tests and headless `TestBackend` smoke tests.

**Resolution order: `SIAP_THEME` (non-empty, trimmed) → `siap.toml: theme` → built-in.**
`XDG_CONFIG_HOME` respected for the base dir (`$XDG_CONFIG_HOME/siap/` else `~/.config/siap/`); `~` expansion only, no full shell expansion. Rationale: matches the already-answered user choices and the `TASKDATA`-style env-override precedent. `siap.toml` is read as minimal TOML (single `theme` key); unknown keys are ignored so future config can grow.

**Parse with the `toml` + `serde` crates; hex as `#rrggbb` (case-insensitive, `#` required).**
Strict full-palette validation: missing role, extra unknown role, or malformed hex rejects the whole file → fallback. `project_palette` entries must name valid accent roles and contain exactly 6 distinct entries. Rationale: strictness keeps the "full palette" contract from the answered questions simple to document and test; lenient partial-merging was considered but rejected because silent inheritance hides typos. If dependency cost is a concern, fallback is a ~100-line hand parser — same strict behavior, no new crates.

**Failure → toast + header-usable warning string returned alongside the Theme.**
Loader returns `(Theme, Option<String>)`; `App` seeds its toast queue with the warning at startup so existing toast rendering needs no change. The warning names the theme and classifies the cause (missing file / parse error / bad value / missing role) with the offending key when known.

## Risks / Trade-offs

- [New `toml`/`serde` deps increase build surface] → Mitigation: pin to widely-used crates already implied by `serde_json`; keep parsing code small so a hand-rolled fallback stays possible.
- [Strict full-palette rejection may annoy users with one typo] → Mitigation: the toast names the exact key/cause; docs show a complete reference theme to copy.
- [`~/.config/siap/` is new surface with no migration] → Mitigation: nothing moves; absence means built-in default, so existing users see zero behavior change.
- [Hex-only, no named colors or alpha] → Mitigation: document `#rrggbb` as the only accepted form; `ratatui::Color::Rgb` has no alpha anyway.

## Migration Plan

Fresh directory — no migration. First launch with no config renders exactly today's UI. Users opt in by creating `~/.config/siap/themes/<name>.toml` (+ optional `siap.toml` with `theme = "<name>"`). Rollback is deleting the selection or file. Docs (`docs/main.md` theme note, new `docs/theme.md` with the full reference listing, `--help` text) ship in the same change.

## Open Questions

- Should `siap.toml` support `theme = "path/to/custom.toml"` (absolute/relative path) in addition to bare names? Currently out of scope — bare `<theme_name>` stem only.
