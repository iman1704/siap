# Tasks

## 1. Backend sync primitive

- [x] 1.1 Add `sync_args()` pure constructor returning `["sync"]` in `src/backend.rs` with a unit test asserting the exact args, verifying with `cargo test sync_args`.
- [x] 1.2 Document the sync helper in `docs/backend.md` alongside the existing command builders, verifying the documented args match `sync_args` output.

## 2. Auto-sync on every write

- [x] 2.1 Run `task sync` inside `App::backend_commit` after successful write batches and before `refresh_from_backend`, keeping warn-but-keep-local failure semantics (re-export still runs, toast reports the sync failure, `sync_ok = false`), verifying with a backend round-trip test where sync succeeds and one where a failing sync keeps the local write.
- [x] 2.2 Update the header sync state so `synced HH:MM` reflects a completed auto-sync cycle and `sync failed` covers sync-step failures, verifying with a headless render test asserting both states.
- [x] 2.3 Update `docs/main.md` backend/operations coverage to include the auto-sync step and its failure behavior, verifying the described order (write → sync → re-export) matches `backend_commit`.

## 3. Background periodic tick

- [x] 3.1 Add a tick in the `run()` event loop that runs `task sync` plus `refresh_from_backend` when the interval constant elapses and no key is pending, resetting the timer after write-triggered syncs, verifying with a test that advances the clock past the interval and observes a sync + re-export with cursor held.
- [x] 3.2 Update `docs/main.md` non-goals/refresh wording (no-daemon note now excludes the in-loop tick) to describe the periodic tick, verifying the documented trigger matches the loop implementation.

## 4. Integration verification

- [x] 4.1 Run `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test`, verifying all stay clean and pass.
- [x] 4.2 Run `openspec validate --change auto-sync-on-every-action`, verifying clean validation with no warnings.
