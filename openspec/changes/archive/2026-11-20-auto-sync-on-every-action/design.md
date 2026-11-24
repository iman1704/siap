# Design

## Context

See `proposal.md` for motivation. Current state (see `src/main.rs`, `src/backend.rs`):

- Every mutating action funnels through `App::backend_commit(batches, ok_toast, fail_prefix)`: each batch runs via `run_backend` → `backend::run_write_with_env`, then `refresh_from_backend` re-exports `+PENDING` / `+COMPLETED`, rebuilds projects/sections, and holds the cursor by `uuid`.
- Failure is exit-status-only; a failed write toasts and preserves state, with no refresh.
- Header health is `last_sync: Option<DateTime<Local>>` + `sync_ok: bool`, rendered as `synced HH:MM` / `sync failed` / `not synced`.
- The event loop in `run()` polls input every 120ms (`event::poll(Duration::from_millis(120))`); there is no background thread, daemon, or file watcher (see `docs/main.md` non-goals).

## Goals / Non-Goals

**Goals:**

- Push local changes and pull remote changes with zero new keys or UI chrome.
- Keep the app fully usable offline or when sync is unconfigured.

**Non-Goals:**

- No sync-before-write (pull-then-push); user chose after-write + periodic tick only.
- No background threads, no config flags, no conflict-resolution UI — `task sync` remains the authority.
- No change to the export/refresh pipeline beyond inserting the sync step.

## Decisions

- **Sync inside `backend_commit`, after writes and before re-export.** The order becomes write batches → `task sync` → `refresh_from_backend`. Rationale: one choke point covers all mutating actions (add, save, done/undone, delete, start/stop, annotate/denotate, depends, section moves, undo, bulk ops) with no per-callsite edits. Alternative (per-action call sites) rejected: easy to miss one.
- **Sync failure degrades to warn-but-keep-local.** On non-zero `task sync` exit, still run the re-export, set `sync_ok = false` + `last_sync = now`, and toast the sync failure instead of the success toast. Rationale: matches the user's chosen failure semantics and the existing "failures preserve state" contract; local data is never at risk. Alternative (hard failure / rollback) rejected: makes the app unusable offline.
- **Periodic tick in the existing event loop, no thread.** Track `last_tick: Instant`; on each 120ms loop iteration, when the interval has elapsed, run `task sync` + `refresh_from_backend` and reset the tick. Single-threaded execution means a tick can never overlap a commit — the loop is either handling a key or ticking. Alternative (spawned thread + channel) rejected: adds concurrency for no benefit and conflicts with the project's simplicity rule.
- **New `backend::sync_args()` pure constructor** returning `["sync"]`, executed through the existing `run_write_with_env` path so `TASKDATA`/`TASKRC` isolation and stderr capture keep working. Rationale: follows the file's established pattern (every command has a pure args builder covered by unit tests). No new failure taxonomy: exit-status-only, same as writes.
- **Tick interval as a named constant (60s).** Rationale: frequent enough to converge idle devices within a minute, rare enough that one extra `task` subprocess per minute is noise. Not spec-visible, so tuning it later changes no contract.
- **Unconfigured sync needs no detection.** If the user has no sync server, `task sync` exits zero (nothing to do) or non-zero (warning path) — both are already handled. Alternative (probe config first) rejected: extra subprocess with no behavioral gain.

## Risks / Trade-offs

- [Risk] `task sync` blocks the UI while the subprocess runs (network I/O on the event-loop thread) → Mitigation: sync is typically sub-second; the tick only fires when no key is waiting (`event::poll` returned pending first is checked before ticking), and per-write sync replaces rather than adds round trips (sync + one re-export, no extra exports).
- [Risk] Sync-failure toast clobbers the write-success toast, so users may miss confirmation → Mitigation: the failure toast names both facts (write saved locally, sync failed); header `sync failed` persists as the durable signal.
- [Risk] Rapid successive writes each pay a sync → Mitigation: accepted; correctness first, and Taskwarrior sync is incremental. Tick timer resets after a write-triggered sync so a burst doesn't immediately re-sync.

## Migration Plan

No data migration. Deploy with the next binary; rollback is reverting this change — local data is untouched either way since `task sync` is the only new subprocess.

## Open Questions

- None. The tick interval (60s) is intentionally a tunable constant, not a spec commitment.
