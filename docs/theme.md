# `theme`

Source: `src/theme.rs`

## Purpose

Owns the color palette behind the TUI. The built-in WarGames Tokyo Night
palette is the default; users override it with one `themes/<name>.toml` file
selected via `siap.toml` or the `SIAP_THEME` environment variable. Any load
failure falls back to the built-in palette with a one-line toast warning.

## What it handles

- Holds the 15 fixed palette roles (`background`, `panel`, `line`, `tint`,
  `ink`, `bright`, `ink2`, `dim`, `blue`, `cyan`, `mint`, `red`, `yellow`,
  `orange`, `magenta`) plus the 6-slot `project_palette` order as a runtime
  `Theme` struct (`Theme::tokyo_night()` is the single source of defaults).
  Every default value comes from `wargames-tokyonight-color-palette.md`;
  `panel` repeats the background and `tint` repeats `line`, so no role uses
  an off-palette blend.
- Strict `#rrggbb` hex parsing (leading `#` required, case-insensitive).
- Dependency-free parsing of the tiny TOML subset themes need
  (`key = "value"` plus a string array for `project_palette`); unknown keys,
  missing roles, malformed hex, or a bad `project_palette` reject the whole
  file so typos never silently half-apply.
- Selection order `SIAP_THEME` (trimmed, non-empty) → `siap.toml: theme` →
  built-in; the config dir is `$XDG_CONFIG_HOME/siap/` else
  `~/.config/siap/`, with themes at `<base>/themes/<name>.toml`.
- On every launch (not `--help`/`--version`) the app checks for
  `<base>/themes/example.toml` and creates it from the built-in Tokyo Night
  reference when missing, so a template deleted before an update is restored.
  Existing files are never overwritten.
- Returns `(Theme, Option<warning>)` so `App` can seed its toast queue at
  startup without changing toast rendering. Validation warnings name the
  reason and point at `docs/theme.md` for the latest template.
- Existing themes stay strict across template changes: a file missing a new
  role, carrying an unknown key, or holding a bad hex/project_palette is
  rejected as a whole and the app runs the built-in palette with that
  one-line toast. Value-only changes (for example the palette-only
  `panel`/`tint` defaults) keep loading the old file as-is; to adopt the
  new defaults, back up `<name>.toml`, copy the reference below, and
  re-apply custom colors.

## What it does not handle

- No rendering or widget code. Render paths in `src/main.rs` read from the
  `Theme` owned by `App`.
- No live reload or in-app picker; restart to switch themes.
- No per-view, per-project, or custom roles beyond the fixed 15 plus order.
- No validation CLI; unknown `siap.toml` keys are ignored.

## Dependencies

- `ratatui` — `Color::Rgb` values stored on `Theme`.
- `std::fs` — read `siap.toml` and theme files.
- `std::env` — `SIAP_THEME`, `XDG_CONFIG_HOME`, `HOME`.
- `std::path` — config/theme path joins.
- `std::collections` — `HashMap`/`HashSet` during strict validation.

## Public API

```rust
pub struct Theme {
    pub background: Color,
    pub panel: Color,
    pub line: Color,
    pub tint: Color,
    pub ink: Color,
    pub bright: Color,
    pub ink2: Color,
    pub dim: Color,
    pub blue: Color,
    pub cyan: Color,
    pub mint: Color,
    pub red: Color,
    pub yellow: Color,
    pub orange: Color,
    pub magenta: Color,
    pub project_palette: [Color; 6],
}

pub fn parse_hex(s: &str) -> Result<Color, String>;
pub fn load_from_str(text: &str, theme_name: &str) -> Result<Theme, String>;
pub fn config_dir() -> Option<PathBuf>;
pub fn theme_file_path(base: &Path, name: &str) -> PathBuf;
pub fn selected_name(env_val: Option<&str>, base: &Path) -> Option<String>;
pub fn load_theme(base: &Path, name_opt: Option<&str>) -> (Theme, Option<String>);
pub fn load() -> (Theme, Option<String>);
pub fn ensure_example_template(base: &Path) -> std::io::Result<()>;

pub const EXAMPLE_THEME_TOML: &str;

pub struct DisplayPrefs {
    pub hide_empty_projects: bool,
    pub hide_empty_tags: bool,
    pub hide_completed: bool,
}

pub fn read_display_prefs(path: &Path) -> DisplayPrefs;
pub fn write_display_prefs(path: &Path, prefs: &DisplayPrefs) -> std::io::Result<()>;
```

- `Theme::tokyo_night()` returns the built-in defaults; `theme.role(name)`
  looks up one role by its file key.
- `parse_hex` accepts only `#rrggbb`.
- `load_from_str` parses and strictly validates one theme file.
- `config_dir` honors `XDG_CONFIG_HOME`, else `~/.config/siap/`.
- `selected_name` implements the `SIAP_THEME` → `siap.toml` → built-in order.
- `load_theme` maps a resolved name to its file and falls back with a warning;
  `load` does the same from the live environment.
- `ensure_example_template` creates `<base>/themes/` and writes
  `example.toml` only when it does not exist; existing files are untouched.
- `EXAMPLE_THEME_TOML` is the installed reference template below; a unit test
  asserts it parses to `Theme::tokyo_night()` so docs never drift.
- `DisplayPrefs` holds the three flat `siap.toml` display keys
  (`hide_empty_projects`, `hide_empty_tags`, `hide_completed`; defaults
  `false`, `false`, `true`). `read_display_prefs` tolerates missing files
  and bad bools by keeping defaults; `write_display_prefs` rewrites the
  three keys in place while preserving `theme` and unknown lines.

## Example

```toml
# Theme template
background = "#0a0f1e"
panel = "#0a0f1e"
line = "#1e2742"
tint = "#1e2742"
ink = "#a8b6d4"
bright = "#d6e2ff"
ink2 = "#8a9abf"
dim = "#3a4a6d"
blue = "#3da9ff"
cyan = "#5ac8ff"
mint = "#5cffc6"
red = "#ff5c6c"
yellow = "#ffcc66"
orange = "#ffbd5e"
magenta = "#ff7a9e"
project_palette = ["blue", "mint", "yellow", "magenta", "cyan", "orange"]
```

```rust
let (theme, warning) = theme::load();
if let Some(w) = warning {
    app.set_toast(w);
}
```
