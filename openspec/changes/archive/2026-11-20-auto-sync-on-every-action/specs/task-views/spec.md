# Spec Delta

## MODIFIED Requirements

### Requirement: Top line and sidebar show counts
The system SHALL render a top tab bar (Inbox, Today, All, then alphabetical project tabs) with per-tab open counts plus right-pinned `open · due · active · synced HH:MM` totals for the current filter, with no view title and no wordmark. Search SHALL NOT appear as a tab and is reachable only via `/`, showing a `SEARCH n` pill at the bar start. Sync state SHALL read ` · synced HH:MM` in dim after a successful auto-sync cycle, ` · sync failed` in yellow after a failed auto-sync or refresh, and ` · not synced` before the first sync. The Search count SHALL reflect the current query. When project tabs overflow, only they scroll with `‹`/`›` indicators while stats stay pinned.

#### Scenario: Counts match filters
- **WHEN** the user switches from Inbox to Today
- **THEN** the tab counts and top-line totals reflect each view's filter results

#### Scenario: Empty views explain themselves
- **WHEN** a view has no matching tasks
- **THEN** the list shows that view's empty hint and no rows

#### Scenario: Top bar omits the view name
- **WHEN** any view renders
- **THEN** the top tab bar shows tabs, counts, and sync state only, with no wordmark and no view title

#### Scenario: Search count follows its query
- **WHEN** the user types `nadia` in Search
- **THEN** the `SEARCH n` pill count equals the number of matching open tasks

#### Scenario: Sync state follows refresh
- **WHEN** a backend refresh succeeds
- **THEN** the top line appends ` · synced HH:MM` with the local refresh time in hours and minutes

#### Scenario: Failed sync warns
- **WHEN** a backend refresh fails
- **THEN** the top line appends ` · sync failed` in yellow and the list, selection, and cursor stay unchanged

#### Scenario: Sync state follows auto-sync
- **WHEN** an auto-sync cycle after a write succeeds
- **THEN** the top line appends ` · synced HH:MM` with the local sync time in hours and minutes

#### Scenario: Failed auto-sync warns but keeps local rows
- **WHEN** a write succeeds but its `task sync` step fails
- **THEN** the top line appends ` · sync failed` in yellow while the re-exported local rows, selection, and cursor stay in place
