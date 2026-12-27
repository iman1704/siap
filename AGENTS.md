# AGENTS.md

Guidance for AI agents working in this repository.

## Project overview

**siap** is an opinionated Taskwarrior TUI: a tabbed task list with a task
inspector, backed by the `task` CLI (Taskwarrior, installed via Homebrew).

- Language/stack, binary, and dependencies: see `Cargo.toml` (Rust, entry
  point `src/main.rs`).
- Platform: macOS on Apple Silicon (arm64).
- Local dev: `./dev/run.sh` runs with an isolated config and task DB under
  `./dev/` (away from `~/.config/siap` and `~/.task`).
- Top-level modules live in `src/`; one doc per module in `docs/`
  (see Documentation below).

## Working agreements

- Prioritise simple readable code; use best practices for the chosen
  language/libraries and general development workflows.
- Always ask questions for clarifications and to choose between ideas
  before making changes. Never make assumptions.
- Do not verify progress with elaborate terminal commands, manual TUI
  launches, shell pipelines, or ad-hoc scripts.
- Do not run extensive testing (full suite, coverage, benchmarks) unless
  asked to.
- Format with `cargo fmt` and lint with `cargo clippy -- -D warnings`;
  both stay clean at all times.

## Commands

```bash
cargo build                 # debug build
./dev/run.sh                # dev run, isolated config + task DB under ./dev/
cargo fmt
cargo clippy -- -D warnings
cargo test <filter>         # e.g. `cargo test smoke`; don't run the full suite unless asked
```

## Unit tests — hard cap 20, target 15

Before adding a test, it must pass this gate. If it fails any item,
strengthen or replace an existing test instead of adding one.

- **One mechanic, one invariant.** State it in one sentence ("mechanic X
  guarantees Y"); every assert must prove that. No cramming several
  behaviours into one test to sneak under the cap. A named past-failure
  regression is fine if it is still one scenario.
- **Important enough.** Guard only a core mechanic (task lifecycle,
  persistence, sections, depends, recurrence, views, sync, search
  ranking, config fallback) whose regression would ship unnoticed in an
  interactive `./dev/run.sh` session. Reject tautologies (literals,
  presets, `Default` fields, parsing its own fixture) and trivial
  cosmetics.
- **Right level, no duplicates.** Backend-touching mechanics are tested
  live only: `backend_app()` + the real `task` binary in a temp
  `TASKDATA`, asserting reloaded/exported state — not the in-memory
  draft/toast alone (unless the toast itself is the mechanic). Pure
  functions get the smallest unit test; mock `App::new()` is only for
  mechanics with no backend path. Never test the same mechanic at both
  mock and live levels. Use `TestBackend` only when layout or caret
  placement *is* the mechanic; assert text, positions, and state —
  not cosmetic `fg`/`bg` colours.
- **Deterministic and isolated.** Unique temp dirs; never touch live
  `~/.task`/`~/.config`; no reliance on mutated process env; stub sync;
  pin the clock where dates matter.
- **Budget.** 20 is a hard cap; target 15. Going above 15 requires
  removing or replacing the weakest existing test in the same change.
  Check the current count with `grep -r '#[test]' src/`.
- **It must be able to fail.** Name the production line whose breakage
  trips the test; if nothing can break it, delete it — along with any
  helper only the deleted test used, so the build stays warning-free.

## Environment & gotchas

- `SIAP_THEME` overrides the theme selected in `siap.toml`;
  `SIAP_SYNC_INTERVAL` sets idle auto-sync seconds (default 60, `0`
  disables).
- `TASKDATA`/`TASKRC` are passed through to the `task` CLI;
  `XDG_CONFIG_HOME` else `~/.config/siap` holds config/themes. On
  launch, a missing `themes/example.toml` is recreated — existing files
  are never overwritten.
- Release: a `vX.Y.Z` git tag must exactly match
  `Cargo.toml`/`Cargo.lock` (enforced in
  `.github/workflows/release.yml`, which ad-hoc-signs the arm64 build).
- Do not add any co-author attribution (e.g. a `Co-Authored-By:`
  trailer) to commit messages, pull request descriptions, or comments
  for this project.

## Documentation

- `docs/` holds one `.md` per top-level module: `docs/<module>.md`
  documents `src/<module>.rs`, or `src/<module>/mod.rs` and its
  submodules when the module is a folder.
- Each doc contains the module's core dependencies, external API
  signatures, and a description of what the module handles. Its purpose
  is an overview and basic reference without having to read the code;
  no extensive technical detail.
- When modifying files, update the corresponding doc accordingly in
  the same change.
- Canonical example: `docs/theme.md`. Each doc follows the same
  structure: title and `Source:` line, then Purpose, What it handles,
  What it does not handle, Dependencies, Public API, and Example
  sections — keep new docs in that shape, overview-level only.
