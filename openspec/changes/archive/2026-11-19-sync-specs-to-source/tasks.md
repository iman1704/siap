# Tasks

## 1. Verify deltas against source

- [x] 1.1 Re-read `src/main.rs` row/inspector/header/footer/help renderers and confirm each delta scenario reads true, verifying with `grep -n "task_row\|completed_row\|rel_row\|render_header\|render_inspector\|row_bar" src/main.rs`
- [x] 1.2 Re-read `src/backend.rs` builders and confirm add/modify/delete/undo/depends/recur/annotation wording, verifying with `cargo test backend 2>&1 | tail -5`

## 2. Validate and review artifacts

- [x] 2.1 Run `openspec validate --change sync-specs-to-source` and fix any warnings, verifying clean validation output
- [x] 2.2 Proofread the 8 delta files for SHALL/MUST voice, WHEN/THEN scenarios, and exact shipped strings (`▎`, `blocked by <ids>`, `synced HH:MM`, `SEARCH n`), verifying by reading each file once

## 3. Integration check

- [x] 3.1 Run `cargo test 2>&1 | tail -10` to confirm no code was touched and the suite still passes, verifying exit code 0

## Workflow follow-up

- Archive the change after review and verify `openspec/specs/*` reflect the synced wording.
