# Spec Delta

## MODIFIED Requirements

### Requirement: Deletes are single-only
The system SHALL delete exactly the confirmed tasks (one task or the whole multi-select) with no cascade; the backend strips each deleted UUID from other tasks' `depends` on refresh.

#### Scenario: Blocker survives a blocked delete
- **WHEN** the user deletes a blocked task (single or as part of a confirmed multi-select)
- **THEN** its blockers stay open and listed with no cascade

#### Scenario: Blocked task survives a blocker delete
- **WHEN** the user deletes a blocker (single or as part of a confirmed multi-select)
- **THEN** the blocked task stays open and unblocks on refresh with no cascade
