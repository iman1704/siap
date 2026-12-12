# task-sync Specification

## Purpose

Keeps the local Taskwarrior replica and the sync server in step automatically, so every local change is pushed and remote changes arrive without leaving the app or running manual commands.

## Requirements

### Requirement: Auto-sync runs after every mutating action
The system SHALL re-export locally after every successful mutating action covering quick-add, popup saves, start/stop, done/undone, delete, undo, annotations, depends links, section moves, and bulk operations, then run `task sync` on a background thread and re-export again when it completes. The final re-export SHALL hold the cursor by stable identity, and the UI thread SHALL NOT block on `task sync`.

#### Scenario: Done pushes and re-exports
- **WHEN** the user completes a task and the write succeeds
- **THEN** the list re-exports immediately, `task sync` runs off the UI thread, and the final re-export holds the cursor by stable identity

#### Scenario: Quick-add pushes and re-exports
- **WHEN** the user commits a quick-add and the write succeeds
- **THEN** the new task renders in its section, `task sync` runs off the UI thread, and the list re-exports again when it finishes

### Requirement: Background tick picks up remote changes
The system SHALL queue `task sync` on a periodic background tick while the app is idle; its completion SHALL re-export the list while holding cursor, selection, and inspector state by stable identity. Only one sync SHALL run at a time. The tick interval SHALL come from `SIAP_SYNC_INTERVAL` in whole seconds and default to 60 when missing or invalid; `0` SHALL disable the background tick while write-triggered sync still runs.

#### Scenario: Idle app converges
- **WHEN** another device pushes a change and the background tick fires
- **THEN** the list reflects the remote state with cursor held by stable identity

#### Scenario: Syncs never overlap
- **WHEN** a mutating action lands or the tick fires while a sync is already in flight
- **THEN** no second sync starts until the in-flight one finishes, and a write that landed meanwhile queues exactly one follow-up sync

#### Scenario: Custom interval is honored
- **WHEN** `SIAP_SYNC_INTERVAL` is set to a positive integer N and N seconds of idle time elapse
- **THEN** the system runs `task sync` plus a re-export once

#### Scenario: Zero disables the background tick
- **WHEN** `SIAP_SYNC_INTERVAL` is set to `0`
- **THEN** the system never runs the background tick, while `task sync` still runs after every successful write

#### Scenario: Invalid value falls back to the default
- **WHEN** `SIAP_SYNC_INTERVAL` is missing, empty, non-numeric, or negative
- **THEN** the system uses a 60-second background tick

### Requirement: Sync failure keeps the local write and warns
The system SHALL treat a failed `task sync` as a warning, never a write failure: the local change stays, the completion re-export still runs, the toast explains the sync failure, and the header shows the sync-failed state.

#### Scenario: Offline write survives
- **WHEN** the write succeeds but `task sync` exits non-zero while offline
- **THEN** the task change remains, the list re-exports when the sync finishes, and the toast reports the sync failure

#### Scenario: Unconfigured sync degrades gracefully
- **WHEN** the user has no sync server configured and `task sync` reports nothing to sync or fails
- **THEN** the local write still succeeds and the app stays usable with a sync warning, never a hard error
