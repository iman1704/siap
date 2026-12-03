# Design

## Context

See `proposal.md` for motivation. Current state: `src/main.rs` defines `const SYNC_TICK_INTERVAL: Duration = Duration::from_secs(60)`. The `run()` event loop polls every 120ms and calls `should_sync_tick(app.last_tick, Instant::now(), SYNC_TICK_INTERVAL)` when no key is pending; `sync_and_refresh()` resets `last_tick`. There is no config file or CLI parser — only a manual `--help` check — but `TASKDATA`/`TASKRC` already configure the backend via environment. Per user decision: env-var only, integer seconds, `0` disables the tick.

## Goals / Non-Goals

**Goals:**
- Make the idle tick interval tunable without touching write-triggered sync or failure handling.
- Keep the default behavior byte-for-byte identical when the variable is unset (60s tick).
- Keep parsing trivial and total (no new crates, no duration-string parser).

**Non-Goals:**
- No config file, CLI flag, or live reload of the interval.
- No per-view or per-network adaptive sync; no backoff or jitter.
- No change to header sync-state rendering or toast wording.

## Decisions

- **Env var `SIAP_SYNC_INTERVAL`, parsed once at startup.** Rationale: matches the existing `TASKDATA`/`TASKRC` env pattern and needs no argument parser. Alternative considered: `--sync-interval` flag (rejected — user chose env-only); both with flag-wins (rejected — extra surface for a single value).
- **Integer seconds with `0` = disabled.** Rationale: simplest contract (`u64` parse); `0` maps naturally to "no tick". Alternative considered: duration strings like `30s`/`5m` (rejected — user chose plain seconds, avoids a parser).
- **Store the resolved interval on `App` (e.g. `sync_interval: Option<Duration>`, `None` = disabled) and keep `SYNC_TICK_INTERVAL` as the default const.** Rationale: `should_sync_tick(last, now, interval)` stays pure and testable; the event loop just passes `app.sync_interval`. Alternative considered: global mutable or re-reading env each tick (rejected — nondeterministic, harder to test).
- **Lenient fallback: missing, empty, non-numeric, or negative → 60s.** Rationale: the app must never fail to launch because of a typo in an optional tuning knob. Negative strings fail `u64` parsing, so they fall into the same path. Alternative considered: erroring or clamping to a minimum (rejected — startup failure for a tuning knob is hostile; clamping hides intent).
- **Tick gating stays unchanged apart from the interval source.** The loop still only ticks when `event::poll` times out (no key pending) and `sync_and_refresh` still resets `last_tick`, so the "never overlaps a write" guarantee is untouched. When disabled, skip the `should_sync_tick` check entirely.

## Risks / Trade-offs

- [Risk] Typo in `SIAP_SYNC_INTERVAL` silently falls back to 60s → Mitigation: document the fallback in `--help` so the default is visible; no log channel exists in the TUI.
- [Risk] Very small values (e.g. `1`) spawn a `task sync` subprocess every second → Mitigation: accepted and documented; the user opted in, and single-threaded loop still serializes syncs.
- [Risk] Very large values delay remote convergence → Mitigation: accepted; write-triggered sync still pushes local changes immediately.

## Migration Plan

- No migration. Existing installs with the variable unset keep the 60s behavior. Rollback is deleting the variable.
- Docs update (`docs/main.md`, `--help`) ships in the same change so the knob is discoverable.
