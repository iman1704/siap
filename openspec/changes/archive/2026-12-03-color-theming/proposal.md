# Proposal

## Why

The palette is hardcoded as `const` colors in `src/main.rs`, so users cannot adjust contrast, match terminal themes, or meet accessibility needs without forking the code. File-based color theming lets each user own their palette while Tokyo Night stays the built-in default.

## What Changes

- Introduce a `themes/` directory under the XDG config folder (`~/.config/siap/themes/`); each theme is one file named `<theme_name>.toml`.
- Each `.toml` theme defines the full palette (all 16 fixed roles: background, panel, line, tint, ink, bright, ink2, dim, blue, cyan, mint, red, yellow, orange, magenta, plus the project-palette order) as hex strings.
- Select the active theme via `~/.config/siap/siap.toml` (`theme = "<name>"`); the `SIAP_THEME` environment variable overrides the config file when set.
- Load and validate the selected theme once at launch; missing files, invalid TOML, or bad hex values fall back to the built-in Tokyo Night palette with a toast warning explaining what went wrong.
- No built-in theme files are shipped; the hardcoded Tokyo Night values remain the code default and the documented reference users copy from.

## Capabilities

### New Capabilities
<!-- None: theming evolves the existing theme behavior rather than introducing a separate behavior. -->

### Modified Capabilities
- `ui-theme`: fixed Tokyo Night palette becomes the built-in default; actual colors resolve from `<theme_name>.toml` in `~/.config/siap/themes/` selected via `siap.toml` / `SIAP_THEME`, with fallback to the default plus a warning toast.

## Impact

- `src/main.rs`: hardcoded color `const`s become a runtime `Theme` (new `src/theme.rs` or equivalent), threaded through render paths and `build_project_colors`; startup theme resolution + toast on fallback.
- New `toml`/`serde` dependency for parsing theme files and `siap.toml` (or minimal manual parsing if dependency-free is preferred — decided in design).
- `docs/main.md` (`No configurable theme` note) and new `docs/theme.md` per repo doc rules; `--help` documents `SIAP_THEME` and the themes directory.
- No change to views, task operations, backend `task` calls, or sync behavior.
