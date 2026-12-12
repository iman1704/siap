# ui-theme Specification

## Purpose

Pins the WarGames Tokyo Night palette and the whitespace-first layout language so every screen stays coherent.

## Requirements

### Requirement: Tokyo Night palette mapping
The system SHALL use the WarGames Tokyo Night palette as the built-in default theme with fixed roles: background and panel `#0a0f1e`, line and cursor/selection tint `#1e2742`, primary text `#a8b6d4`, bright `#d6e2ff`, secondary `#8a9abf`, faint `#3a4a6d`, focus blue `#3da9ff`, tags cyan `#5ac8ff`, active mint `#5cffc6`, danger red `#ff5c6c`, warm yellow `#ffcc66`, numbers orange `#ffbd5e`, and blocked magenta `#ff7a9e`. Every built-in role value SHALL come from `wargames-tokyonight-color-palette.md`; repeating a palette color across roles is allowed where a single tone serves both. The active theme MAY replace every role value, but the roles themselves SHALL stay fixed. There SHALL be no completed-green `#4af28a`; completed checks render as `✓` in line color with dim text.

#### Scenario: Priority colors carry meaning
- **WHEN** rows show H, M, and L under the default theme
- **THEN** H renders red, M yellow, and L faint, matching urgency at a glance

#### Scenario: Custom theme keeps role semantics
- **WHEN** a custom theme replaces the palette values
- **THEN** H still renders the theme's danger role, M the theme's warm role, and L the theme's faint role, so meaning survives recoloring

### Requirement: Blank space groups information
The system SHALL separate the inspector with a blank gutter, cushion the quick-add, find line, sections, and completed tail with blank lines, and use no row boxes, column rules, or list borders. The footer `rule_line` and the bordered inspector and help panels SHALL remain as shipped chrome.

#### Scenario: Airy list
- **WHEN** the list renders sections and the completed tail
- **THEN** blank lines — not boxes — separate each group, with the footer rule above the hints and bordered inspector and help panels intact

### Requirement: Bright-versus-dim hierarchy

The system SHALL render the current and important elements bright (cursor row, titles, wordmark), secondary information mid-tone (counts, metadata), and faint chrome dim (hints, gutters, dividers).

#### Scenario: Cursor pops quietly

- **WHEN** the cursor rests on a row
- **THEN** its description renders bold bright with a blue marker while neighbors stay mid-tone

### Requirement: Text glyph markers
The system SHALL use text glyphs for state: `▎` cyan cursor, `▌` blue selection, `◉` start indicator only for active tasks, `✓` completed in line color with dim text, and bare blue recurrence text with no `↻` glyph. The UI MUST NOT render `[ ]`, `[×]`, or `○` on list rows (the inspector annotation footer hint `a add · [ ] select · D delete` SHALL remain), and MUST NOT render a project-dot glyph. Project identity SHALL be carried by the project name's color.

#### Scenario: State reads without color
- **WHEN** a selected active task renders
- **THEN** its `▌` blue selection accent and `◉` start indicator read correctly even ignoring color, with the `▎` cyan cursor on the cursor row

#### Scenario: Pending row has no start glyph
- **WHEN** a pending task renders
- **THEN** its start column is blank and no `○` appears

#### Scenario: Recurring row carries the recurrence glyph
- **WHEN** a task repeats weekly
- **THEN** its row shows bare blue `weekly` recurrence text with no `↻` glyph before any `blocked` trailer

#### Scenario: Project name carries identity
- **WHEN** a `work` task renders in a mixed view
- **THEN** `work` renders in its project color with no `●` dot

### Requirement: Project colors are deterministic

The system SHALL assign each project a color deterministically from the palette's non-danger accents (blue, mint, yellow, magenta, cyan, and orange). The color SHALL remain stable across refreshes and SHALL be used in the sidebar and on row project names. When two project names collide, the system SHALL resolve to the next free palette color so currently listed projects have distinct colors.

#### Scenario: Same project keeps its color

- **WHEN** the app refreshes and the project set is unchanged
- **THEN** every project keeps the same color

#### Scenario: Current projects get distinct colors

- **WHEN** two projects would resolve to the same palette slot
- **THEN** the later project in sorted order takes the next free palette color

#### Scenario: Sidebar and row agree

- **WHEN** a project renders in the sidebar and on a task row
- **THEN** both use the same project color

### Requirement: Theme files live in the config themes directory
The system SHALL load themes from `~/.config/siap/themes/` where each theme is one file named `<theme_name>.toml` (lowercase kebab-case stem, `.toml` extension). The config folder SHALL be `~/.config/siap/` (respecting `XDG_CONFIG_HOME` when set).

#### Scenario: Theme name maps to file
- **WHEN** the active theme name is `tokyo-storm`
- **THEN** the system reads `~/.config/siap/themes/tokyo-storm.toml`

#### Scenario: XDG override is honored
- **WHEN** `XDG_CONFIG_HOME` is set to `/custom/cfg`
- **THEN** the system reads themes from `/custom/cfg/siap/themes/`

### Requirement: Active theme is selectable via config and env
The system SHALL resolve the active theme name as: `SIAP_THEME` when set to a non-empty value, else the `theme` key in `~/.config/siap/siap.toml`, else the built-in default. A missing `siap.toml` or missing `theme` key SHALL mean the built-in default.

#### Scenario: Env overrides config file
- **WHEN** `siap.toml` sets `theme = "a"` and `SIAP_THEME` is `b`
- **THEN** the system loads theme `b`

#### Scenario: No selection uses the built-in default
- **WHEN** neither `SIAP_THEME` nor `siap.toml` names a theme
- **THEN** the system renders the built-in Tokyo Night palette with no warning

### Requirement: Theme files define the full palette
Each theme file SHALL define all 15 color roles (`background`, `panel`, `line`, `tint`, `ink`, `bright`, `ink2`, `dim`, `blue`, `cyan`, `mint`, `red`, `yellow`, `orange`, `magenta`) as `#rrggbb` hex strings. It MAY define `project_palette` as an array of 6 role names setting the project-color order; when absent the default order SHALL be blue, mint, yellow, magenta, cyan, orange.

#### Scenario: Full palette theme loads
- **WHEN** the theme file defines all 15 roles with valid hex
- **THEN** every UI element renders with the theme's values

#### Scenario: Missing role is invalid
- **WHEN** the theme file omits a role or uses a non-hex value
- **THEN** the theme is rejected and the fallback requirement applies

### Requirement: Invalid themes fall back with a warning
The system SHALL fall back to the built-in Tokyo Night palette when the selected theme file is missing, unparseable, or fails validation. It SHALL surface a one-line toast warning naming the theme and the reason (missing file, parse error, or bad value) while keeping the app fully usable.

#### Scenario: Missing theme file warns and continues
- **WHEN** the selected theme has no matching `.toml` file
- **THEN** the app starts on the built-in palette with a toast naming the missing theme

#### Scenario: Broken theme warns and continues
- **WHEN** the selected theme file has invalid TOML or a bad hex value
- **THEN** the app starts on the built-in palette with a toast describing the failure
