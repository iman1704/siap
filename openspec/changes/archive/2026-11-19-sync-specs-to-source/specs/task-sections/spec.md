# Spec Delta

## MODIFIED Requirements

### Requirement: User manages sections without config syntax
The system SHALL let users add, rename, and remove sections through UI actions only: `A` opens a footer prompt for a new section name, `R` prompts to rename the cursor task's section, and `X` prompts to remove an empty section. Quick-add drafts SHALL inherit the cursor section in project views, so committing there writes that `siapsection` value. No operation may require `task config` commands.

#### Scenario: User adds a section
- **WHEN** the user presses `A`, types `Someday`, and presses `Enter`
- **THEN** a new empty section appears in the registry, renders with count 0, and tasks can be moved into it

#### Scenario: User renames a section
- **WHEN** the user presses `R` on a task in `Later`, types `Someday`, and presses `Enter`
- **THEN** `Later` is renamed and every task with that section moves to `Someday`

#### Scenario: Rename refuses an unsectioned task
- **WHEN** the user presses `R` on a task with no `siapsection` value
- **THEN** the prompt does not open and a hint explains the task has no section

#### Scenario: Adding a duplicate is refused
- **WHEN** the user adds a section name already in the registry
- **THEN** no duplicate is created and a hint explains the section exists

#### Scenario: Renaming to an existing section is refused
- **WHEN** the user renames a section to a name already in the registry
- **THEN** the rename is refused and every task keeps its current section

#### Scenario: Removing a non-empty section is refused
- **WHEN** the user presses `X` and names a section that still holds tasks
- **THEN** the section stays and a hint explains tasks must move out first

#### Scenario: Removing an empty section succeeds
- **WHEN** the user presses `X` and names an empty section
- **THEN** the section leaves the registry and no task changes

#### Scenario: Prompt cancel leaves sections unchanged
- **WHEN** the user presses `esc` in the `A`, `R`, or `X` prompt
- **THEN** no section is added, renamed, or removed

#### Scenario: Quick-add inherits the cursor section
- **WHEN** the user commits a task while the cursor is on a section task or header in a project view
- **THEN** the stored task carries that section value and renders under that section

### Requirement: Quick-add leaves the section unset
The system SHALL NOT write a `siapsection` value when quick-add runs outside a section context (Search, Inbox, Today, All, or an unsectioned cursor); the task SHALL render in the unsectioned flat list until the user moves it. In a project view with a section cursor, the inherited section SHALL be written.

#### Scenario: Added task has no section value
- **WHEN** the user commits a task from the add box in All with an empty section draft
- **THEN** the stored task has no `siapsection` attribute

#### Scenario: Added task starts unsectioned
- **WHEN** the user commits a task while viewing a project with sections but the cursor is not on a section
- **THEN** the task renders in the flat unsectioned list until an explicit move
