# Tasks

## 1. Theme loading foundation

- [x] 1.1 Add `toml` (+ `serde`) dependency and create `src/theme.rs` with `Theme` struct, `Theme::tokyo_night()` matching today's hardcoded hex, and strict `#rrggbb` hex parsing; verify with `cargo test theme` covering default values and hex reject cases.
- [x] 1.2 Implement theme file loading and selection (`SIAP_THEME` → `siap.toml: theme` → built-in, XDG base dir, `<theme_name>.toml` mapping, full-palette + `project_palette` validation, `(Theme, Option<warning>)` return); verify with `cargo test theme` covering env override, missing file fallback, and bad-TOML/bad-hex warnings.
- [x] 1.3 Document the new module as `docs/theme.md` per repo doc rules (purpose, what it handles, dependencies, public API, example theme file); verify the documented example file parses via a unit test or a `cargo test theme` fixture check.

## 2. Wire theme through the TUI

- [x] 2.1 Store `Theme` on `App`, replace hardcoded color const uses in render paths and make `build_project_colors` follow the theme's palette order, seeding the startup toast from the loader warning; verify with `cargo test smoke` and `cargo clippy -- -D warnings` clean.
- [x] 2.2 Update `--help` output plus `docs/main.md` (replace the "No configurable theme" note with the themes directory, selection order, and fallback behavior); verify help text mentions `SIAP_THEME` and docs match the implemented paths by running the documented lookup manually.

## 3. Integration verification

- [x] 3.1 Run `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test` and verify all stay clean/passing, plus a manual launch with a custom `themes/<name>.toml` selected via `SIAP_THEME` confirming the UI recolors and a bad theme falls back with a toast.
