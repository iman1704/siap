Project overview

Important notes
- Prioritise simple readable codes
- Use best practices for the chosen language and libraries as well as general development workflows
- Always ask questions for clarifications and to choose between ideas before making changes
- Never make assumptions

Development workflow
- Do not verify progress with elaborate terminal commands, manual TUI launches, shell pipelines, or ad-hoc scripts.
- Do not run extensive testing commands (full suite, coverage, benchmarks) unless asked to.
- Format with `cargo fmt` and lint with `cargo clippy -- -D warnings`; both stay clean at all times.

Documentation
- `docs/` holds one `.md` per top-level module: `docs/<module>.md` documents `src/<module>.rs`, or `src/<module>/mod.rs` and its submodules when the module is a folder.
- Each doc contains the module's core dependencies, external API signatures, and a description of what the module handles. Its purpose is an overview and basic reference without having to read the code; no extensive technical detail.
- When modifying files, update the corresponding doc accordingly in the same change.
- Canonical example: `docs/theme.md` for reference. Each doc follows the same structure: title and `Source:` line, then Purpose, What it handles, What it does not handle, Dependencies, Public API, and Example sections — keep new docs in that shape, overview-level only, no extensive technical detail.

