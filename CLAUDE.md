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
cargo test               # 151 inline #[test]s in src/*.rs — per AGENTS.md, don't run the full suite unless asked; prefer `cargo test <filter>`
```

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
