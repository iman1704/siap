# Spec Delta

## MODIFIED Requirements

### Requirement: Background tick picks up remote changes
The system SHALL run `task sync` plus a re-export on a periodic background tick while the app is idle, holding cursor, selection, and inspector state by stable identity. The tick interval SHALL come from `SIAP_SYNC_INTERVAL` in whole seconds and default to 60 when missing or invalid; `0` SHALL disable the background tick while write-triggered sync still runs.

#### Scenario: Idle app converges
- **WHEN** another device pushes a change and the background tick fires
- **THEN** the list reflects the remote state with cursor held by stable identity

#### Scenario: Tick never overlaps a write
- **WHEN** a mutating action is in flight while the tick fires
- **THEN** the tick waits for the write's sync cycle to finish and never runs two syncs concurrently

#### Scenario: Custom interval is honored
- **WHEN** `SIAP_SYNC_INTERVAL` is set to a positive integer N and N seconds of idle time elapse
- **THEN** the system runs `task sync` plus a re-export once

#### Scenario: Zero disables the background tick
- **WHEN** `SIAP_SYNC_INTERVAL` is set to `0`
- **THEN** the system never runs the background tick, while `task sync` still runs after every successful write

#### Scenario: Invalid value falls back to the default
- **WHEN** `SIAP_SYNC_INTERVAL` is missing, empty, non-numeric, or negative
- **THEN** the system uses a 60-second background tick
