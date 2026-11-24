# Spec Delta

## MODIFIED Requirements

### Requirement: Priority defaults and urgency stay read-only
The system SHALL render absent priority as `L` and SHALL treat urgency as a read-only computed value that refreshes from the backend and renders inline on each row with a dim `urgency` column label above.

#### Scenario: Missing priority renders P3
- **WHEN** a task has no priority value
- **THEN** the row shows `L` styling (absent priority renders `L`)

#### Scenario: Urgency refreshes after save
- **WHEN** the user changes priority and saves
- **THEN** the displayed urgency updates on the next refresh and renders inline on the row under the `urgency` header label

### Requirement: Completed tail shows recent completions
The system SHALL render the dimmed COMPLETED tail from recently completed tasks sorted by completion time descending and capped at ten, still filtered by the current view, and the Today tail SHALL omit active tasks.

#### Scenario: Tail is capped by recency
- **WHEN** more than ten tasks match the tail filter
- **THEN** only the ten most recently completed render and active tasks are omitted from the tail

#### Scenario: Tail respects the current view
- **WHEN** the user opens a project view
- **THEN** the tail shows only recent completions from that project and omits active tasks

### Requirement: Writes persist through the backend
The system SHALL persist quick-add (including `depends`, recurrence, and cursor-section stamp), popup saves (including per-UUID `depends` add/remove and recurrence set/clear), start and stop, done, undone (`modify status:pending`), undo, single or bulk delete of only the confirmed tasks, section moves, annotation add/remove (`annotate`/`denotate`), and bulk operations to the backend store.

#### Scenario: Done persists across restart
- **WHEN** the user completes a task and restarts the app
- **THEN** the task remains completed

#### Scenario: Undone persists across restart
- **WHEN** the user reopens a completed task and restarts the app
- **THEN** the task remains pending

#### Scenario: Delete removes children
- **WHEN** the user deletes a task that participates in `depends`
- **THEN** only that confirmed task leaves the open list and relations resolve on refresh with no cascade

#### Scenario: Delete removes only the confirmed tasks
- **WHEN** the user deletes one task or a multi-select that participates in `depends`
- **THEN** only those confirmed tasks leave the open list and relations resolve on refresh with no cascade

#### Scenario: Recurrence persists across restart
- **WHEN** the user sets `weekly` recurrence with a due date and restarts the app
- **THEN** the task still reads `weekly` and still shows the recurrence badge

#### Scenario: Annotation persists across restart
- **WHEN** the user adds an annotation and restarts the app
- **THEN** the note still renders on the task

#### Scenario: Quick-add stamps the cursor section
- **WHEN** the user commits a quick-add with the cursor on a section
- **THEN** the write includes the cursor-section stamp and the new task appears in that section

### Requirement: Undo reverts the last backend change
The system SHALL revert the most recent backend mutation on `u` (or `Ctrl+z`) via the backend `undo` command, then re-export and park the cursor on the first task. A failed undo SHALL toast and preserve the list.

#### Scenario: Undo after done
- **WHEN** the user completes a task then presses `u`
- **THEN** the task returns to pending, the list re-exports, and the cursor parks on the first task

#### Scenario: Failed undo preserves state
- **WHEN** the backend undo command fails
- **THEN** the toast explains the failure and no rows change
