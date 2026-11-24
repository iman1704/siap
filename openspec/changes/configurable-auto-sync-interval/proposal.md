# Proposal

## Why

The background auto-sync tick is hardcoded to 60 seconds, so users on metered, offline, or multi-device setups cannot tune how often `task sync` runs while idle. A configurable interval lets each user trade freshness against noise without changing the write-through sync behavior.

## What Changes

- Read the background tick interval from the `SIAP_SYNC_INTERVAL` environment variable (integer seconds) at launch; missing or invalid values fall back to 60s.
- `SIAP_SYNC_INTERVAL=0` disables the background tick entirely; write-triggered `task sync` after every mutating action still runs.
- Positive values set the idle tick period; the tick still fires only when no key is pending and still resets after write-triggered syncs.
- Surface the variable and the 60s default in `--help` output.

## Capabilities

### New Capabilities
<!-- None: this change tunes an existing behavior rather than introducing a new cohesive behavior. -->

### Modified Capabilities
- `task-sync`: background tick interval becomes configurable via `SIAP_SYNC_INTERVAL` with a 60s default, and `0` disables the background tick.

## Impact

- `src/main.rs`: `SYNC_TICK_INTERVAL` const becomes a runtime value stored on `App`, read once at startup from the environment; event-loop tick check, `should_sync_tick` call sites, and related tests.
- `src/main.rs` help text (`print_help`) to document the variable and default.
- `docs/main.md`: periodic tick description (currently "every 60s (`SYNC_TICK_INTERVAL`)").
- No new dependencies; no change to write-triggered sync, failure handling, or header sync-state rendering.
