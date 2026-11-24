# Spec Delta

## MODIFIED Requirements

### Requirement: Refresh follows launch write and manual key

The system SHALL load live data on launch, run `task sync` plus a reload after every successful write, run `task sync` plus a reload on a periodic background tick, and reload on the manual refresh key for external changes.

#### Scenario: Manual refresh picks up external edits

- **WHEN** the user presses the refresh key after editing tasks elsewhere
- **THEN** the list reflects the external state with cursor held by stable identity

#### Scenario: Write triggers sync then reload

- **WHEN** the user completes a mutating action and the write succeeds
- **THEN** the system runs `task sync` and the list reloads with cursor held by stable identity

#### Scenario: Background tick syncs then reloads

- **WHEN** the background tick fires while the app is idle
- **THEN** the system runs `task sync` and the list reloads with cursor held by stable identity

### Requirement: Failures toast and preserve state

The system SHALL define a failed backend command by non-zero process exit status only, report it in the toast with the trimmed `stderr` (falling back to trimmed `stdout`), and keep the existing list, selection, and cursor unchanged. A failed `task sync` SHALL NOT discard a successful local write: the list still reloads from the local export, the toast reports the sync failure, and the header shows the sync-failed state. Taskwarrior validation text printed with exit status 0 SHALL be treated as success.

#### Scenario: Failed write keeps the list

- **WHEN** a write command exits non-zero
- **THEN** the toast explains the failure and no rows change

#### Scenario: Exit-zero output counts as success

- **WHEN** a write command exits zero even with warning-like text on stdout or stderr
- **THEN** the write counts as successful and the list refreshes from the backend

#### Scenario: Failed sync keeps the local write

- **WHEN** a write succeeds but `task sync` exits non-zero
- **THEN** the list still reloads from the local export, the toast reports the sync failure, and the header shows the sync-failed state
