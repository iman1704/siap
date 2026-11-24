# Tasks

## 1. Interval resolution

- [x] 1.1 Add `SIAP_SYNC_INTERVAL` parsing (integer seconds; missing/empty/non-numeric/negative → 60s default, `0` → disabled) as a pure helper, verifying with a unit test covering missing, `0`, positive, invalid, and negative inputs.
- [x] 1.2 Store the resolved interval on `App` at startup (keeping `SYNC_TICK_INTERVAL` as the 60s default const), verifying with a unit test that `App` defaults to 60s without the variable and to disabled with `0`.

## 2. Event-loop wiring and docs

- [x] 2.1 Gate the idle tick on the stored interval (skip the `should_sync_tick` check when disabled, otherwise use the stored duration), verifying with the existing tick tests plus a disabled-interval case asserting no sync fires past the default period.
- [x] 2.2 Document `SIAP_SYNC_INTERVAL` and the 60s default in `--help` output and update the `docs/main.md` tick line, verifying the help text renders the variable and the doc no longer claims a fixed 60s.

## 3. Integration checks

- [x] 3.1 Run `cargo fmt`, `cargo clippy -- -D warnings`, the sync/tick test subset, and `openspec validate --change configurable-auto-sync-interval`, verifying all stay clean.
