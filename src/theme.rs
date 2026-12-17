//! Color theme loading for siap.
//!
//! The built-in WarGames Tokyo Night palette is the default; users opt in by creating
//! `themes/<name>.toml` under the config dir (`~/.config/siap/`, honoring
//! `XDG_CONFIG_HOME`) and selecting it via `siap.toml` (`theme = "<name>"`)
//! or the `SIAP_THEME` environment override.
//!
//! Parsing is dependency-free on purpose: only the tiny subset we need
//! (`key = "value"` plus a string array for `project_palette`) is supported,
//! with strict full-palette validation.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use ratatui::style::Color;

/// All 15 palette roles, in docs order.
pub const ROLE_NAMES: [&str; 15] = [
    "background",
    "panel",
    "line",
    "tint",
    "ink",
    "bright",
    "ink2",
    "dim",
    "blue",
    "cyan",
    "mint",
    "red",
    "yellow",
    "orange",
    "magenta",
];

/// Accent roles allowed in `project_palette`.
pub const ACCENT_ROLES: [&str; 7] = ["blue", "cyan", "mint", "red", "yellow", "orange", "magenta"];

/// Built-in project-color order when a theme omits `project_palette`.
pub const DEFAULT_PROJECT_ORDER: [&str; 6] =
    ["blue", "mint", "yellow", "magenta", "cyan", "orange"];

/// Number of project palette slots. Fixed: themes validate exactly this many.
pub const PROJECT_SLOTS: usize = 6;

/// Runtime palette. Every render path reads from here; there are no color
/// consts elsewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

impl Theme {
    /// WarGames Tokyo Night defaults. Every role resolves to a color from
    /// `wargames-tokyonight-color-palette.md`; `panel` repeats the background
    /// and `tint` repeats `line`, keeping the built-in theme palette-only.
    pub fn tokyo_night() -> Self {
        let blue = Color::Rgb(61, 169, 255);
        let mint = Color::Rgb(92, 255, 198);
        let yellow = Color::Rgb(255, 204, 102);
        let magenta = Color::Rgb(255, 122, 158);
        let cyan = Color::Rgb(90, 200, 255);
        let orange = Color::Rgb(255, 189, 94);
        Self {
            background: Color::Rgb(10, 15, 30),
            panel: Color::Rgb(10, 15, 30),
            line: Color::Rgb(30, 39, 66),
            tint: Color::Rgb(30, 39, 66),
            ink: Color::Rgb(168, 182, 212),
            bright: Color::Rgb(214, 226, 255),
            ink2: Color::Rgb(138, 154, 191),
            dim: Color::Rgb(58, 74, 109),
            blue,
            cyan,
            mint,
            red: Color::Rgb(255, 92, 108),
            yellow,
            orange,
            magenta,
            project_palette: [blue, mint, yellow, magenta, cyan, orange],
        }
    }

    /// Look up a role by its theme-file name.
    pub fn role(&self, name: &str) -> Option<Color> {
        match name {
            "background" => Some(self.background),
            "panel" => Some(self.panel),
            "line" => Some(self.line),
            "tint" => Some(self.tint),
            "ink" => Some(self.ink),
            "bright" => Some(self.bright),
            "ink2" => Some(self.ink2),
            "dim" => Some(self.dim),
            "blue" => Some(self.blue),
            "cyan" => Some(self.cyan),
            "mint" => Some(self.mint),
            "red" => Some(self.red),
            "yellow" => Some(self.yellow),
            "orange" => Some(self.orange),
            "magenta" => Some(self.magenta),
            _ => None,
        }
    }
}

/// Strict `#rrggbb` parser: `#` required, exactly 6 hex digits,
/// case-insensitive.
pub fn parse_hex(s: &str) -> Result<Color, String> {
    let s = s.trim();
    let hex = s
        .strip_prefix('#')
        .ok_or_else(|| format!("bad hex '{s}': must start with '#'"))?;
    if hex.len() != 6 {
        return Err(format!("bad hex '{s}': must be #rrggbb"));
    }
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("bad hex '{s}': must be #rrggbb"));
    }
    let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| format!("bad hex '{s}'"))?;
    let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| format!("bad hex '{s}'"))?;
    let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| format!("bad hex '{s}'"))?;
    Ok(Color::Rgb(r, g, b))
}

/// Strip an inline `#` comment that is outside quotes.
fn strip_comment(line: &str) -> &str {
    let mut in_single = false;
    let mut in_double = false;
    for (i, c) in line.char_indices() {
        match c {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            '#' if !in_single && !in_double => return line[..i].trim_end(),
            _ => {}
        }
    }
    line
}

/// Unquote a TOML basic/literal string. Returns `None` when malformed.
fn unquote(s: &str) -> Option<String> {
    let s = s.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        let inner = &s[1..s.len() - 1];
        if inner.contains('"') || inner.contains('\n') {
            return None;
        }
        // Minimal escapes: `\\` and `\"` only; anything else stays literal.
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('\\') => out.push('\\'),
                    Some('"') => out.push('"'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => return None,
                }
            } else {
                out.push(c);
            }
        }
        Some(out)
    } else if s.len() >= 2 && s.starts_with('\'') && s.ends_with('\'') {
        let inner = &s[1..s.len() - 1];
        if inner.contains('\'') {
            return None;
        }
        Some(inner.to_string())
    } else {
        None
    }
}

/// Parse a `["a", "b"]` string array. Returns `None` when malformed.
fn parse_string_array(s: &str) -> Option<Vec<String>> {
    let s = s.trim();
    if !s.starts_with('[') || !s.ends_with(']') {
        return None;
    }
    let inner = s[1..s.len() - 1].trim();
    if inner.is_empty() {
        return Some(Vec::new());
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    for c in inner.chars() {
        match c {
            '\'' if !in_double => {
                in_single = !in_single;
                cur.push(c);
            }
            '"' if !in_single => {
                in_double = !in_double;
                cur.push(c);
            }
            ',' if !in_single && !in_double => {
                let item = unquote(cur.trim())?;
                out.push(item);
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    if in_single || in_double || cur.trim().is_empty() {
        if !cur.trim().is_empty() {
            out.push(unquote(cur.trim())?);
        } else if in_single || in_double {
            return None;
        }
    } else {
        out.push(unquote(cur.trim())?);
    }
    Some(out)
}

/// Split `key = value` on the first `=` outside quotes.
fn split_kv(line: &str) -> Option<(&str, &str)> {
    let mut in_single = false;
    let mut in_double = false;
    for (i, c) in line.char_indices() {
        match c {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            '=' if !in_single && !in_double => {
                return Some((line[..i].trim(), line[i + 1..].trim()));
            }
            _ => {}
        }
    }
    None
}

/// Parse theme file text into a [`Theme`], with strict full-palette
/// validation. `theme_name` only appears in error strings.
pub fn load_from_str(text: &str, theme_name: &str) -> Result<Theme, String> {
    let mut values: HashMap<String, String> = HashMap::new();
    let mut palette_raw: Option<Vec<String>> = None;
    let mut seen_keys: HashSet<String> = HashSet::new();

    for (lineno, raw) in text.lines().enumerate() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let (key, val) = split_kv(line).ok_or_else(|| {
            format!(
                "theme '{theme_name}': parse error on line {}: expected key = value",
                lineno + 1
            )
        })?;
        if !seen_keys.insert(key.to_string()) {
            return Err(format!(
                "theme '{theme_name}': parse error on line {}: duplicate key '{key}'",
                lineno + 1
            ));
        }
        if key == "project_palette" {
            let arr = parse_string_array(val).ok_or_else(|| {
                format!(
                    "theme '{theme_name}': parse error on line {}: bad value for 'project_palette'",
                    lineno + 1
                )
            })?;
            palette_raw = Some(arr);
            continue;
        }
        if !ROLE_NAMES.contains(&key) {
            return Err(format!(
                "theme '{theme_name}': parse error on line {}: unknown key '{key}'",
                lineno + 1
            ));
        }
        let v = unquote(val).ok_or_else(|| {
            format!(
                "theme '{theme_name}': parse error on line {}: bad value for '{key}'",
                lineno + 1
            )
        })?;
        values.insert(key.to_string(), v);
    }

    let get = |role: &str| -> Result<Color, String> {
        match values.get(role) {
            None => Err(format!("theme '{theme_name}': missing '{role}'")),
            Some(v) => parse_hex(v)
                .map_err(|e| format!("theme '{theme_name}': bad value for '{role}': {e}")),
        }
    };
    let mut theme = Theme::tokyo_night();
    theme.background = get("background")?;
    theme.panel = get("panel")?;
    theme.line = get("line")?;
    theme.tint = get("tint")?;
    theme.ink = get("ink")?;
    theme.bright = get("bright")?;
    theme.ink2 = get("ink2")?;
    theme.dim = get("dim")?;
    theme.blue = get("blue")?;
    theme.cyan = get("cyan")?;
    theme.mint = get("mint")?;
    theme.red = get("red")?;
    theme.yellow = get("yellow")?;
    theme.orange = get("orange")?;
    theme.magenta = get("magenta")?;

    let order: Vec<String> = palette_raw.unwrap_or_else(|| {
        DEFAULT_PROJECT_ORDER
            .iter()
            .map(|s| s.to_string())
            .collect()
    });
    if order.len() != 6 {
        return Err(format!(
            "theme '{theme_name}': bad value for 'project_palette': must list exactly 6 roles"
        ));
    }
    let mut seen = HashSet::new();
    let mut palette = [Color::Reset; 6];
    for (i, name) in order.iter().enumerate() {
        let name = name.trim();
        if !ACCENT_ROLES.contains(&name) {
            return Err(format!(
                "theme '{theme_name}': bad value for 'project_palette': unknown role '{name}'"
            ));
        }
        if !seen.insert(name.to_string()) {
            return Err(format!(
                "theme '{theme_name}': bad value for 'project_palette': duplicate role '{name}'"
            ));
        }
        palette[i] = theme
            .role(name)
            .ok_or_else(|| format!("theme '{theme_name}': unknown role '{name}'"))?;
    }
    theme.project_palette = palette;
    Ok(theme)
}

/// Resolve the config base dir (`.../siap`) from explicit values.
/// Pure for unit testing; see [`config_dir`] for the env version.
pub fn config_dir_from_parts(xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    if let Some(xdg) = xdg.map(str::trim).filter(|s| !s.is_empty()) {
        return Some(PathBuf::from(xdg).join("siap"));
    }
    let home = home.map(str::trim).unwrap_or_default();
    if home.is_empty() {
        return None;
    }
    Some(PathBuf::from(home).join(".config").join("siap"))
}

/// Config base dir honoring `XDG_CONFIG_HOME`, else `~/.config/siap/`.
pub fn config_dir() -> Option<PathBuf> {
    config_dir_from_parts(
        std::env::var("XDG_CONFIG_HOME").ok().as_deref(),
        std::env::var("HOME").ok().as_deref(),
    )
}

/// Theme file path for `<base>/themes/<name>.toml`.
pub fn theme_file_path(base: &Path, name: &str) -> PathBuf {
    base.join("themes").join(format!("{name}.toml"))
}

/// Display prefs stored flat in `siap.toml` (Option A).
/// Missing keys fall back to defaults: empty sections shown, COMPLETED hidden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayPrefs {
    pub hide_empty_projects: bool,
    pub hide_empty_tags: bool,
    pub hide_completed: bool,
}

impl Default for DisplayPrefs {
    fn default() -> Self {
        Self {
            hide_empty_projects: false,
            hide_empty_tags: false,
            hide_completed: true,
        }
    }
}

/// Parse one TOML bool (`true` / `false`, bare, case-sensitive).
fn parse_bool(s: &str) -> Option<bool> {
    match s.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Read the three `hide_*` keys from `siap.toml`. Missing files, parse
/// errors, or missing keys fall back to [`DisplayPrefs::default`].
/// Unknown keys are ignored; a malformed bool keeps its default.
pub fn read_display_prefs(path: &Path) -> DisplayPrefs {
    let mut prefs = DisplayPrefs::default();
    let Ok(text) = std::fs::read_to_string(path) else {
        return prefs;
    };
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, val)) = split_kv(line) else {
            continue;
        };
        // Bool values are bare; tolerate a quoted "true"/"false" too.
        let normalized = unquote(val).unwrap_or_else(|| val.to_string());
        let Some(b) = parse_bool(&normalized) else {
            continue;
        };
        match key {
            "hide_empty_projects" => prefs.hide_empty_projects = b,
            "hide_empty_tags" => prefs.hide_empty_tags = b,
            "hide_completed" => prefs.hide_completed = b,
            _ => {}
        }
    }
    prefs
}

/// Write the three `hide_*` keys into `siap.toml`, preserving `theme` and
/// any other lines. Missing file/parent dirs are created. Existing keys are
/// replaced in place; absent keys are appended.
pub fn write_display_prefs(path: &Path, prefs: &DisplayPrefs) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let mut seen = std::collections::HashSet::new();
    let mut out: Vec<String> = Vec::new();
    for raw in text.lines() {
        let trimmed = strip_comment(raw).trim();
        let key = if trimmed.is_empty() {
            None
        } else {
            split_kv(trimmed).map(|(k, _)| k.to_string())
        };
        match key.as_deref() {
            Some("hide_empty_projects") => {
                seen.insert("hide_empty_projects");
                out.push(format!(
                    "hide_empty_projects = {}",
                    prefs.hide_empty_projects
                ));
            }
            Some("hide_empty_tags") => {
                seen.insert("hide_empty_tags");
                out.push(format!("hide_empty_tags = {}", prefs.hide_empty_tags));
            }
            Some("hide_completed") => {
                seen.insert("hide_completed");
                out.push(format!("hide_completed = {}", prefs.hide_completed));
            }
            _ => out.push(raw.to_string()),
        }
    }
    for (key, val) in [
        ("hide_empty_projects", prefs.hide_empty_projects),
        ("hide_empty_tags", prefs.hide_empty_tags),
        ("hide_completed", prefs.hide_completed),
    ] {
        if !seen.contains(key) {
            out.push(format!("{key} = {val}"));
        }
    }
    let mut content = out.join("\n");
    if !content.is_empty() {
        content.push('\n');
    }
    std::fs::write(path, content)
}

/// Read the `theme` key from `siap.toml`. Missing files, parse errors, or a
/// missing/empty key all mean "no selection" (built-in default, no warning).
pub fn read_theme_name_from_file(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let (key, val) = split_kv(line)?;
        if key == "theme" {
            let v = unquote(val)?;
            let v = v.trim();
            if v.is_empty() {
                return None;
            }
            return Some(v.to_string());
        }
        // Unknown keys are ignored so config can grow.
    }
    None
}

/// Resolve the active theme name: `SIAP_THEME` (trimmed, non-empty) wins,
/// else the `theme` key in `<base>/siap.toml`, else built-in (`None`).
pub fn selected_name(env_val: Option<&str>, base: &Path) -> Option<String> {
    if let Some(name) = env_val.map(str::trim).filter(|s| !s.is_empty()) {
        return Some(name.to_string());
    }
    read_theme_name_from_file(&base.join("siap.toml"))
}

/// A theme name is a bare stem: no path separators or parent refs.
fn valid_theme_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains('/')
        && !name.contains('\\')
        && name != "."
        && name != ".."
        && !name.contains("..")
}

/// Load the selected theme, falling back to Tokyo Night with a one-line
/// warning on any failure. `name_opt` is the resolved selection (`None`
/// means built-in with no warning).
pub fn load_theme(base: &Path, name_opt: Option<&str>) -> (Theme, Option<String>) {
    let Some(name) = name_opt.map(str::trim).filter(|s| !s.is_empty()) else {
        return (Theme::tokyo_night(), None);
    };
    if !valid_theme_name(name) {
        return (
            Theme::tokyo_night(),
            Some(format!("theme '{name}': bad value: use a bare theme name")),
        );
    }
    let path = theme_file_path(base, name);
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => {
            return (
                Theme::tokyo_night(),
                Some(format!(
                    "theme '{name}' not found: expected {}",
                    path.display()
                )),
            );
        }
    };
    match load_from_str(&text, name) {
        Ok(theme) => (theme, None),
        Err(warning) => (
            Theme::tokyo_night(),
            Some(format!(
                "{warning}; using built-in defaults (see docs/theme.md for latest template)"
            )),
        ),
    }
}

/// Load with the real environment and config dir.
pub fn load() -> (Theme, Option<String>) {
    let env_val = std::env::var("SIAP_THEME").ok();
    let Some(base) = config_dir() else {
        // No home to read from: only an explicit env name warns.
        return match env_val.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(name) => (
                Theme::tokyo_night(),
                Some(format!("theme '{name}' not found: no config dir")),
            ),
            None => (Theme::tokyo_night(), None),
        };
    };
    let name = selected_name(env_val.as_deref(), &base);
    load_theme(&base, name.as_deref())
}

/// Complete reference theme matching the Tokyo Night defaults. Seeded into
/// the config themes directory on first launch and covered by a parse test.
pub const EXAMPLE_THEME_TOML: &str = r##"# Theme template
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
"##;

/// Ensure `<base>/themes/example.toml` exists and holds the reference theme.
/// Runs on every launch, recreating a missing template after an update or
/// deletion. Existing files are never overwritten, so user edits survive.
pub fn ensure_example_template(base: &Path) -> std::io::Result<()> {
    use std::io::Write;

    let dir = base.join("themes");
    std::fs::create_dir_all(&dir)?;
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dir.join("example.toml"))
    {
        Ok(mut file) => file.write_all(EXAMPLE_THEME_TOML.as_bytes()),
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_matches_palette_hex() {
        let t = Theme::tokyo_night();
        assert_eq!(t.background, Color::Rgb(10, 15, 30));
        assert_eq!(t.panel, Color::Rgb(10, 15, 30));
        assert_eq!(t.line, Color::Rgb(30, 39, 66));
        assert_eq!(t.tint, Color::Rgb(30, 39, 66));
        assert_eq!(t.ink, Color::Rgb(168, 182, 212));
        assert_eq!(t.bright, Color::Rgb(214, 226, 255));
        assert_eq!(t.ink2, Color::Rgb(138, 154, 191));
        assert_eq!(t.dim, Color::Rgb(58, 74, 109));
        assert_eq!(t.blue, Color::Rgb(61, 169, 255));
        assert_eq!(t.cyan, Color::Rgb(90, 200, 255));
        assert_eq!(t.mint, Color::Rgb(92, 255, 198));
        assert_eq!(t.red, Color::Rgb(255, 92, 108));
        assert_eq!(t.yellow, Color::Rgb(255, 204, 102));
        assert_eq!(t.orange, Color::Rgb(255, 189, 94));
        assert_eq!(t.magenta, Color::Rgb(255, 122, 158));
        assert_eq!(
            t.project_palette,
            [t.blue, t.mint, t.yellow, t.magenta, t.cyan, t.orange]
        );
    }

    #[test]
    fn hex_parsing_accepts_case_insensitive_and_rejects_bad() {
        assert_eq!(parse_hex("#0A0F1E"), Ok(Color::Rgb(10, 15, 30)));
        assert_eq!(parse_hex("#ff5c6c"), Ok(Color::Rgb(255, 92, 108)));
        for bad in [
            "", "ff5c6c", "#ff5c6", "#ff5c6cc", "#zzzzzz", "#12345", "red", "# 123456",
        ] {
            assert!(parse_hex(bad).is_err(), "expected reject: {bad}");
        }
    }

    #[test]
    fn example_theme_parses_to_default() {
        let theme = load_from_str(EXAMPLE_THEME_TOML, "example").expect("example parses");
        assert_eq!(theme, Theme::tokyo_night());
    }

    #[test]
    fn example_template_is_seeded_when_missing_without_overwriting() {
        let base = std::env::temp_dir().join(format!(
            "siap-theme-template-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        ensure_example_template(&base).unwrap();
        let path = theme_file_path(&base, "example");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), EXAMPLE_THEME_TOML);

        // An existing file is a user's theme now: never overwrite it.
        std::fs::write(&path, "# custom\n").unwrap();
        ensure_example_template(&base).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "# custom\n");

        // Every launch checks again: a deleted template comes back.
        std::fs::remove_file(&path).unwrap();
        ensure_example_template(&base).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), EXAMPLE_THEME_TOML);
        std::fs::remove_dir_all(&base).ok();
    }

    #[test]
    fn missing_role_is_invalid() {
        let text = EXAMPLE_THEME_TOML.replace("red = \"#ff5c6c\"\n", "");
        let err = load_from_str(&text, "t").unwrap_err();
        assert!(err.contains("missing 'red'"), "{err}");
    }

    #[test]
    fn bad_hex_is_invalid() {
        let text = EXAMPLE_THEME_TOML.replace("#ff5c6c", "red");
        let err = load_from_str(&text, "t").unwrap_err();
        assert!(err.contains("bad value for 'red'"), "{err}");
    }

    #[test]
    fn unknown_role_is_invalid() {
        let text = format!("{EXAMPLE_THEME_TOML}banana = \"#ffffff\"\n");
        let err = load_from_str(&text, "t").unwrap_err();
        assert!(err.contains("parse error"), "{err}");
    }

    #[test]
    fn bad_project_palette_is_invalid() {
        let text = EXAMPLE_THEME_TOML.replace(
            r#"["blue", "mint", "yellow", "magenta", "cyan", "orange"]"#,
            r#"["blue", "blue", "yellow", "magenta", "cyan", "orange"]"#,
        );
        let err = load_from_str(&text, "t").unwrap_err();
        assert!(err.contains("project_palette"), "{err}");
    }

    #[test]
    fn env_overrides_config_file() {
        let dir = std::env::temp_dir().join(format!(
            "siap-theme-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("siap.toml"), "theme = \"a\"\n").unwrap();
        assert_eq!(selected_name(Some("b"), &dir), Some("b".to_string()));
        assert_eq!(selected_name(None, &dir), Some("a".to_string()));
        assert_eq!(selected_name(Some("  "), &dir), Some("a".to_string()));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn missing_file_falls_back_with_warning() {
        let dir = std::env::temp_dir().join(format!(
            "siap-theme-missing-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(dir.join("themes")).unwrap();
        let (theme, warning) = load_theme(&dir, Some("ghost"));
        assert_eq!(theme, Theme::tokyo_night());
        let w = warning.expect("warning");
        assert!(w.contains("ghost") && w.contains("not found"), "{w}");
        // No selection means no warning.
        let (theme, warning) = load_theme(&dir, None);
        assert_eq!(theme, Theme::tokyo_night());
        assert!(warning.is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn bad_toml_and_bad_hex_warn() {
        let dir = std::env::temp_dir().join(format!(
            "siap-theme-bad-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(dir.join("themes")).unwrap();
        std::fs::write(dir.join("themes").join("broken.toml"), "background = \n").unwrap();
        let (_, w) = load_theme(&dir, Some("broken"));
        assert!(w.unwrap().contains("parse error"));
        std::fs::write(
            dir.join("themes").join("badhex.toml"),
            EXAMPLE_THEME_TOML.replace("#ff5c6c", "nope"),
        )
        .unwrap();
        let (_, w) = load_theme(&dir, Some("badhex"));
        assert!(w.unwrap().contains("bad value for 'red'"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn docs_example_parses_to_default() {
        let docs = std::fs::read_to_string("docs/theme.md").expect("docs/theme.md readable");
        let start = docs.find("```toml").expect("toml block in docs");
        let rest = &docs[start + "```toml".len()..];
        let end = rest.find("```").expect("toml block end in docs");
        let template = rest[..end].trim();
        assert_eq!(template, EXAMPLE_THEME_TOML.trim(), "docs match template");
        let theme = load_from_str(template, "docs").expect("docs example parses");
        assert_eq!(theme, Theme::tokyo_night());
    }

    #[test]
    fn xdg_override_is_honored() {
        assert_eq!(
            config_dir_from_parts(Some("/custom/cfg"), Some("/home/u")),
            Some(PathBuf::from("/custom/cfg/siap"))
        );
        assert_eq!(
            config_dir_from_parts(None, Some("/home/u")),
            Some(PathBuf::from("/home/u/.config/siap"))
        );
        assert_eq!(config_dir_from_parts(None, None), None);
    }

    #[test]
    fn display_prefs_default_hides_completed_only() {
        let prefs = DisplayPrefs::default();
        assert!(!prefs.hide_empty_projects);
        assert!(!prefs.hide_empty_tags);
        assert!(prefs.hide_completed);
    }

    #[test]
    fn display_prefs_missing_file_uses_defaults() {
        let dir = std::env::temp_dir().join(format!(
            "siap-prefs-missing-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let prefs = read_display_prefs(&dir.join("siap.toml"));
        assert_eq!(prefs, DisplayPrefs::default());
    }

    #[test]
    fn display_prefs_round_trip_preserves_theme() {
        let dir = std::env::temp_dir().join(format!(
            "siap-prefs-roundtrip-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = dir.join("siap.toml");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, "theme = \"dracula\"\n").unwrap();
        let prefs = DisplayPrefs {
            hide_empty_projects: true,
            hide_empty_tags: false,
            hide_completed: true,
        };
        write_display_prefs(&path, &prefs).unwrap();
        assert_eq!(read_display_prefs(&path), prefs);
        assert_eq!(
            read_theme_name_from_file(&path),
            Some("dracula".to_string())
        );
        // Second write replaces in place instead of duplicating keys.
        write_display_prefs(
            &path,
            &DisplayPrefs {
                hide_empty_projects: false,
                hide_empty_tags: true,
                hide_completed: false,
            },
        )
        .unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.matches("hide_empty_projects").count(), 1);
        assert_eq!(text.matches("hide_completed").count(), 1);
        assert_eq!(
            read_display_prefs(&path),
            DisplayPrefs {
                hide_empty_projects: false,
                hide_empty_tags: true,
                hide_completed: false,
            }
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn display_prefs_bad_bool_keeps_default() {
        let dir = std::env::temp_dir().join(format!(
            "siap-prefs-bad-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = dir.join("siap.toml");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, "hide_completed = maybe\n").unwrap();
        let prefs = read_display_prefs(&path);
        assert!(prefs.hide_completed, "bad bool keeps default true");
        std::fs::remove_dir_all(&dir).ok();
    }
}
