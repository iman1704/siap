# siap

Opinionated Taskwarrior TUI. Tabbed task list with a task inspector, backed by the `task` CLI.

## Prerequisites

- macOS on Apple Silicon (arm64)
- [Taskwarrior](https://taskwarrior.org/) — installed automatically as a Homebrew dependency

## Install with Homebrew

```sh
brew install iman1704/tap/siap
```

This taps `iman1704/homebrew-tap` and installs the `siap` binary.

## Run

```sh
siap
```

## Local dev run (isolated config + task DB)

Keeps custom `siap.toml`/themes and test tasks inside `./dev/`,
away from `~/.config/siap` and `~/.task`:

```sh
./dev/run.sh
```

- Config: `dev/config/siap/siap.toml`, themes in `dev/config/siap/themes/`
  (starts with `example.toml`, the Tokyo Night defaults).
- Task DB: `dev/data/` with a generated `dev/taskrc`
  (`XDG_CONFIG_HOME`, `TASKDATA`, and `TASKRC` are set by the script).
- `SIAP_THEME` still overrides `siap.toml` when set.

## Upgrade

```sh
brew upgrade iman1704/tap/siap
```

## Uninstall

```sh
brew uninstall siap
```

## Roadmap
- [ ] Sync
- [ ] Color themes
- [ ] Custom hotkeys

## License

MIT
