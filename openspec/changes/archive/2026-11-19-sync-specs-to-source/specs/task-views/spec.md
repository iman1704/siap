# Spec Delta

## MODIFIED Requirements

### Requirement: Top line and sidebar show counts
The system SHALL render a top tab bar (Inbox, Today, All, then alphabetical project tabs) with per-tab open counts plus right-pinned `open · due · active · synced HH:MM` totals for the current filter, with no view title and no wordmark. Search SHALL NOT appear as a tab and is reachable only via `/`, showing a `SEARCH n` pill at the bar start. Sync state SHALL read ` · synced HH:MM` in dim after a successful refresh, ` · sync failed` in yellow after a failed refresh, and ` · not synced` before the first refresh. The Search count SHALL reflect the current query. When project tabs overflow, only they scroll with `‹`/`›` indicators while stats stay pinned.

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

### Requirement: Sidebar lists current taskwarrior projects
The system SHALL list Inbox, Today, and All as pinned tabs followed by every project that currently appears on a task, sorted alphabetically, with no sidebar, no dim rule, no `taskwarrior, tamed` tagline, and no trailing `uda.siapsection` label. Search SHALL NOT appear as a tab and is reachable only via `/`. Projects that no longer appear MUST be removed on refresh. When the active project disappears, the view SHALL fall back to All.

#### Scenario: Projects follow current tasks
- **WHEN** a task gains project `reading`
- **THEN** the tab bar lists `reading` after the permanent tabs without a restart

#### Scenario: Stale project leaves the sidebar
- **WHEN** the last task carrying `reading` is completed, deleted, or moved to another project, and the app refreshes
- **THEN** `reading` no longer appears in the tab bar

#### Scenario: Permanent views always remain
- **WHEN** the task list is empty
- **THEN** Inbox, Today, and All still render as pinned tabs

#### Scenario: Search sits above Inbox
- **WHEN** the header renders
- **THEN** Search has no tab and `/` opens it with a `SEARCH n` pill at the bar start ahead of Inbox

#### Scenario: Projects sort alphabetically
- **WHEN** projects `zeta` and `alpha` exist
- **THEN** `alpha` renders before `zeta` after the permanent tabs

#### Scenario: Active project disappears
- **WHEN** the user is viewing `reading` and the last `reading` task is removed on refresh
- **THEN** the view falls back to All and the tab highlight follows it

#### Scenario: Project count follows its tasks
- **WHEN** a project has open tasks
- **THEN** its tab count matches those tasks

#### Scenario: Search sits outside tabs
- **WHEN** the header renders
- **THEN** Search has no tab and `/` opens it with a `SEARCH n` pill at the bar start

### Requirement: Sidebar previews the view under the cursor
The system SHALL cycle header tabs with `Tab`/`Shift+Tab` with no wrap-around and `1`-`9` jumps, without `h`/`l` view switching. `Tab` SHALL work even with the inspector open. Entering Search SHALL start in input mode. On launch the highlight SHALL match the initial view. There SHALL be no sidebar focus, preview, or `Enter`/`l` confirm step.

#### Scenario: Arrow previews each view
- **WHEN** the user presses `Tab` or `Shift+Tab` to cycle tabs
- **THEN** each press switches to the next or previous tab view immediately with no wrap-around and no separate preview step

#### Scenario: Enter confirms the preview
- **WHEN** the user cycles to a tab with `Tab`
- **THEN** that view is active immediately with no `Enter`/`l` confirm step

#### Scenario: Entering Search starts in input mode
- **WHEN** the user presses `/` or selects Search
- **THEN** Search opens in input mode with the cursor ready to type

#### Scenario: Launch highlight matches the initial view
- **WHEN** the app launches
- **THEN** the highlighted tab is the same view that the list shows

#### Scenario: Tab cycles views
- **WHEN** the user presses `Tab` in any view including with the inspector open
- **THEN** the view advances to the next tab with no wrap-around
