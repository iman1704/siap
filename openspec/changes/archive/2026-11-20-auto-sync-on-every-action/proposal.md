# Proposal

## Why

Siap writes only to the local Taskwarrior replica today (`task add/modify/done/...` + re-export). Users who sync via Taskserver / `task sync` must leave the app or run a manual command to push and pull, so multi-device state drifts until they remember. Running `task sync` automatically on every action plus a background tick keeps local and remote in step with no new keys to learn.

## What Changes

- Run `task sync` automatically after every successful mutating action (add, popup save, done/undone, delete, start/stop, annotate/denotate, depends add/remove, section move, undo, bulk operations), then re-export.
- Add a background periodic `task sync` + re-export tick so an idle app still picks up remote changes.
- Sync failures never lose the local write: keep the re-exported list, toast a `sync failed` warning, and mark the header sync state yellow.
- Skip gracefully when sync is unconfigured or offline: `task sync` no-op/failure degrades to the warn-but-keep-local path, never a hard error.
- No new UI chrome, keys, or config surface: always on.

## Capabilities

### New Capabilities

- `task-sync`: automatic Taskserver sync on every mutating action and on a background tick, with warn-but-keep-local failure semantics.

### Modified Capabilities

- `taskwarrior-backend`: refresh-after-write requirement expands to include the auto-sync step; failure requirement expands to cover sync-step failures.
- `task-views`: header sync-state requirement expands so `synced HH:MM` / `sync failed` reflects the auto-sync outcome, not just export refresh health.

## Impact

- `src/backend.rs`: new `task sync` arg builder + runner helper (pure args for tests, subprocess wrapper reuse).
- `src/main.rs`: `backend_commit` path gains a sync step; new background tick in the event loop; `last_sync` / `sync_ok` and toast wiring updated.
- No new dependencies; `task` binary remains the only backend. Performance risk is one extra subprocess per write plus periodic ticks — design must keep the UI non-blocking and avoid overlapping syncs.
