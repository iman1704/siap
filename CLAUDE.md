# CLAUDE.md

Guidance for Claude Code when working in this repository.

## Project overview

**siap** is an opinionated Taskwarrior TUI: a tabbed task list with a task
inspector, backed by the `task` CLI (Taskwarrior, installed via Homebrew).

- Language/stack: Rust (edition 2021) + ratatui + crossterm, with `serde_json`,
  `chrono`, and `nucleo-matcher`. See `Cargo.toml`.
- Binary: `siapv2`, entry point `src/main.rs`.
- Platform: macOS on Apple Silicon (arm64).
- Local dev: `./dev/run.sh` runs with an isolated config and task DB under
  `./dev/` (away from `~/.config/siap` and `~/.task`).

Top-level modules, one doc per module in `docs/`:

- `src/main.rs` — entry point; see `docs/main.md`.
- `src/backend.rs` — talks to the `task` CLI; see `docs/backend.md`.
- `src/search.rs` — fuzzy search; see `docs/search.md`.
- `src/theme.rs` — color themes; see `docs/theme.md`.

## Commands

```bash
cargo build              # debug build
./dev/run.sh             # dev run with isolated config + task DB under ./dev/
cargo fmt
cargo clippy -- -D warnings
cargo test               # 15 inline #[test]s in src/*.rs (hard limit 20, see Unit tests) — per AGENTS.md, don't run the full suite unless asked; prefer `cargo test <filter>` (e.g. `cargo test smoke` for the main.rs tests)
```

## Unit tests — hard limit 20, target 15

Before adding a test, it must pass this gate. If it fails any item, don't add it —
strengthen or replace an existing test instead.

1. **One mechanic, one invariant.** State the mechanic in one sentence
   ("mechanic X guarantees Y"). Every assert must prove that invariant —
   sequential steps of a single lifecycle are fine; unrelated branches are not.
2. **No cramming.** Never bundle several behaviours or cases into one test to
   sneak under the limit. A second behaviour needs its own justification and
   its own slot under item 9.
3. **Important enough.** The test must guard a core mechanic (task lifecycle,
   persistence, sections, depends, recurrence, views, sync, search ranking,
   config fallback) whose regression would ship without being noticed in an
   interactive `./dev/run.sh` session. Trivially visible cosmetics don't qualify.
4. **Right level, no duplicates.** Backend-touching mechanics are tested **live
   only**: `backend_app()` + the real `task` binary in a temp `TASKDATA`, with
   asserts on reloaded/exported state — not the in-memory draft/toast alone
   (unless the toast itself is the mechanic). Pure functions get the smallest
   unit test. Mock `App::new()` is only for mechanics with no backend path
   (e.g. section-registry ordering, caret placement). Never test the same
   mechanic at both mock and live levels.
5. **Minimal rendering.** `TestBackend` only when layout or caret placement
   *is* the mechanic. Assert text, positions, and state tokens — not cosmetic
   `fg`/`bg` colours.
6. **Named regressions allowed.** A test may encode a past failure if its name
   or a comment states the prevented failure — still one scenario.
7. **No tautologies.** Reject tests that assert literals equal themselves
   (palettes, presets, `Default` fields), parse their own fixture, or guard
   removed features.
8. **Deterministic and isolated.** Unique temp dirs; never touch live
   `~/.task`/`~/.config`; no reliance on mutated process env; stub sync;
   pin the clock where dates matter.
9. **Budget.** 20 is a hard cap; the working target is 15, leaving leeway for
   future core mechanics. Going above 15 requires removing or replacing the
   weakest existing test in the same change, and updating the count in this
   file in the same change.
10. **It must be able to fail.** Name the production line whose breakage trips
    the test; if nothing can break it, delete it. Delete helpers that only
    deleted tests used, so the test build stays warning-free.

Current 15 (each covers exactly one mechanic):

- Live backend (`src/main.rs`, `smoke`, real `task` binary):
  `start_stop_done_holds_cursor`,
  `quick_add_writes_no_section`,
  `popup_edit_saves_property`,
  `section_move_persists`,
  `depends_blocks_until_complete`,
  `clearing_recurrence_detaches_earlier`,
  `views_isolate_inbox_and_project`,
  `failed_sync_keeps_local_write`,
  `completed_tail_capped_and_filtered`,
  `undo_restores_last_completion`.
- Pure/render (`src/main.rs`): `section_registry_ordering`,
  `add_box_caret_follows_description`.
- `src/search.rs`: `field_weights_order`,
  `words_match_across_fields`.
- `src/theme.rs`: `missing_theme_falls_back`.

## Environment & gotchas

- `SIAP_THEME` overrides the theme selected in `siap.toml`; `SIAP_SYNC_INTERVAL`
  sets idle auto-sync seconds (default 60, `0` disables).
- `TASKDATA`/`TASKRC` are passed through to the `task` CLI; `XDG_CONFIG_HOME`
  else `~/.config/siap` holds config/themes. On launch, a missing
  `themes/example.toml` is recreated — existing files are never overwritten.
- Release: a `vX.Y.Z` git tag must exactly match `Cargo.toml`/`Cargo.lock`
  (enforced in `.github/workflows/release.yml`, which ad-hoc-signs the arm64 build).
- Do not add any co-author attribution (e.g. a `Co-Authored-By:` trailer) to
  commit messages, pull request descriptions, or comments for this project.

@AGENTS.md
