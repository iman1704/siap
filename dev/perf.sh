#!/usr/bin/env bash
# Smoke perf check for siap (standalone script, not a CI gate yet).
#
# Builds the release binary, then runs it under a pseudo-tty against an
# isolated task DB and measures:
#   1. binary size                         (bytes, checked against a budget)
#   2. idle CPU + RSS, empty database      (the redraw-every-tick floor)
#   3. idle CPU + RSS, large database      (render + refresh cost at scale)
#
# CPU is sampled with `ps` as %CPU over the idle window (user+sys, whole
# process tree). RSS is in KB. `/usr/bin/time -l` max-resident-set is
# reported alongside the sampled RSS.
#
# Exit code: nonzero only when a budget is exceeded (or the app fails to
# start/quit). Budgets are deliberately loose (2x headroom over the day-one
# numbers) so this catches blowups — a busy idle loop, an unbounded retain —
# not 10% wiggles. Tighten them as the baselines settle.
#
# Each run that completes its measurements appends a block to dev/perf.log
# (tracked in git): timestamp, script version, commit + date + tag,
# build-dirty flag, rustc, machine/power, run params, budgets, results.
# Aborted/incomplete runs are not logged; --no-log skips logging entirely.
#
# Usage:
#   ./dev/perf.sh [--binary PATH] [--keep] [--no-log] [--log PATH]
#                 [--tasks N] [--warmup SECS] [--idle SECS]
#                 [--cpu-max PCT] [--rss-max KB]
#                 [--large-cpu-max PCT] [--large-rss-max KB] [--size-max BYTES]
#
# Env overrides (same names as flags): PERF_TASKS, PERF_WARMUP, PERF_IDLE,
# PERF_CPU_MAX, PERF_RSS_MAX, PERF_LARGE_CPU_MAX, PERF_LARGE_RSS_MAX,
# PERF_SIZE_MAX, PERF_LOG.
#
# Requires: python3 (pty driver), /usr/bin/time, task (Taskwarrior).
# State is isolated in a temp dir (TASKDATA/XDG_CONFIG_HOME), removed on exit
# unless --keep. Nothing touches ~/.config/siap or ~/.task.
set -euo pipefail

# Bump on methodology changes (seeding, sampling, defaults). Recorded in
# dev/perf.log so runs before/after a change are not compared blindly.
PERF_SCRIPT_VERSION="1.0.0"

DEV_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(dirname "$DEV_DIR")"
LOG_FILE=${PERF_LOG:-"$DEV_DIR/perf.log"}
NO_LOG=0
declare -A METRICS=()   # measurement label (empty|seeded) -> cpu_avg cpu_max rss_avg rss_max

# --- budgets (loose on purpose; see header) ---------------------------------
# Binary: debug builds are ~30-60 MB, release ~5-8 MB. The cap is sized for
# release; it will fail on a debug binary and say so.
SIZE_MAX=${PERF_SIZE_MAX:-15000000}          # 15 MB
CPU_MAX=${PERF_CPU_MAX:-5.0}                 # %CPU idle, empty DB
RSS_MAX=${PERF_RSS_MAX:-131072}              # 128 MB RSS idle, empty DB
LARGE_CPU_MAX=${PERF_LARGE_CPU_MAX:-10.0}    # %CPU idle, seeded DB
LARGE_RSS_MAX=${PERF_LARGE_RSS_MAX:-262144}  # 256 MB RSS idle, seeded DB
TASKS=${PERF_TASKS:-5000}                    # seeded pending tasks
WARMUP=${PERF_WARMUP:-3}                     # seconds before sampling
IDLE=${PERF_IDLE:-5}                         # seconds sampled

BIN=""
BIN_KIND=""   # "release" when built in-script, "custom" when --binary given
KEEP=0
usage() {
  sed -n '2,42p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
  exit 0
}
while [ $# -gt 0 ]; do
  case "$1" in
    --binary) BIN="$2"; shift 2 ;;
    --keep) KEEP=1; shift ;;
    --log) LOG_FILE="$2"; shift 2 ;;
    --no-log) NO_LOG=1; shift ;;
    --tasks) TASKS="$2"; shift 2 ;;
    --warmup) WARMUP="$2"; shift 2 ;;
    --idle) IDLE="$2"; shift 2 ;;
    --cpu-max) CPU_MAX="$2"; shift 2 ;;
    --rss-max) RSS_MAX="$2"; shift 2 ;;
    --large-cpu-max) LARGE_CPU_MAX="$2"; shift 2 ;;
    --large-rss-max) LARGE_RSS_MAX="$2"; shift 2 ;;
    --size-max) SIZE_MAX="$2"; shift 2 ;;
    -h|--help) usage ;;
    *) echo "perf.sh: unknown arg: $1" >&2; exit 2 ;;
  esac
done

fail=0
check() { # check LABEL VALUE LIMIT UNIT
  if awk -v v="$2" -v lim="$3" 'BEGIN{exit !(v+0 > lim+0)}'; then
    printf '  FAIL  %-28s %s %s (budget %s %s)\n' "$1" "$2" "$4" "$3" "$4"
    fail=1
  else
    printf '  ok    %-28s %s %s (budget %s %s)\n' "$1" "$2" "$4" "$3" "$4"
  fi
}

trap 'rc=$?; if [ "$rc" -ne 0 ]; then echo "perf.sh: aborted (exit $rc)" >&2; fi; [ "$KEEP" = 1 ] || rm -rf "$TMPROOT"' EXIT

TMPROOT="$(mktemp -d "${TMPDIR:-/tmp}/siap-perf.XXXXXX")"
CONFIG_DIR="$TMPROOT/config"
DATA_DIR="$TMPROOT/data"
TASKRC="$TMPROOT/taskrc"
mkdir -p "$CONFIG_DIR/siap/themes" "$DATA_DIR"
printf 'data.location=%s\nconfirmation=no\n' "$DATA_DIR" > "$TASKRC"
export XDG_CONFIG_HOME="$CONFIG_DIR" TASKDATA="$DATA_DIR" TASKRC
# No background sync during measurement: it would spawn `task` children whose
# CPU/RSS are not the app's, and network latency would skew the samples.
export SIAP_SYNC_INTERVAL=0

echo "perf workspace: $TMPROOT"
[ "$KEEP" = 1 ] && echo "  (--keep: workspace retained; live DB at $DATA_DIR)"

# --- run metadata (for the log) -------------------------------------------------
# Commit/date/tag come from HEAD; tag falls back to `git describe` (nearest
# tag + commits-since) and then "none". The dirty flag is scoped to build-
# influencing paths (src, Cargo.toml/lock, this script): docs-only edits do
# not invalidate a run. Machine/power/load explain cross-machine noise.
RUN_TS=$(date '+%Y-%m-%dT%H:%M:%S%z' 2>/dev/null || date '+%Y-%m-%dT%H:%M:%S')
COMMIT_HASH=$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo "unknown")
COMMIT_DATE=$(git -C "$ROOT" log -1 --format=%ad --date=short 2>/dev/null || echo "unknown")
TAG=$(git -C "$ROOT" describe --tags --always 2>/dev/null || echo "none")
if git -C "$ROOT" status --porcelain -- src Cargo.toml Cargo.lock \
     dev/perf.sh >/dev/null 2>&1 \
   && [ -n "$(git -C "$ROOT" status --porcelain -- src Cargo.toml Cargo.lock \
              dev/perf.sh 2>/dev/null)" ]; then
  DIRTY=yes
elif git -C "$ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  DIRTY=no
else
  DIRTY=unknown
fi
RUSTC_VER=$(rustc --version 2>/dev/null | awk '{print $2}' || echo "unknown")
MACH_CHIP=$(sysctl -n machdep.cpu.brand_string 2>/dev/null | tr -d ' ' || uname -m)
MACH_ARCH=$(uname -m)
MACH_CORES=$(sysctl -n hw.ncpu 2>/dev/null || echo "?")
MACH_OS=$(sw_vers -productVersion 2>/dev/null || uname -s)
if command -v pmset >/dev/null 2>&1; then
  PWR=$(pmset -g ps 2>/dev/null | head -1 | grep -q "AC Power" && echo AC || echo battery)
else
  PWR=unknown
fi
LOAD1=$(uptime 2>/dev/null | sed -n 's/.*load averages:[[:space:]]*//p' | tr ',' ' ' | awk '{print $1}' || echo "?")
[ -n "$LOAD1" ] || LOAD1="?"

# --- binary ------------------------------------------------------------------
if [ -z "$BIN" ]; then
  echo "==> building release binary (cargo build --release)"
  (cd "$ROOT" && cargo build --release)
  BIN="$ROOT/target/release/siapv2"
  BIN_KIND=release
else
  BIN_KIND=custom
fi
[ -x "$BIN" ] || { echo "perf.sh: binary not executable: $BIN" >&2; exit 1; }
command -v task >/dev/null || { echo "perf.sh: 'task' (Taskwarrior) not found in PATH" >&2; exit 1; }
command -v python3 >/dev/null || { echo "perf.sh: python3 not found" >&2; exit 1; }

echo "==> binary: $BIN"
SIZE=$(stat -f%z "$BIN" 2>/dev/null || stat -c%s "$BIN")
check "binary size" "$SIZE" "$SIZE_MAX" "bytes"

# --- pty driver ---------------------------------------------------------------
# Runs the TUI attached to a pty in raw mode (it refuses to behave on a pipe),
# waits out the warmup, then samples %CPU/RSS of the process tree every 0.5s
# for the idle window. RSS is totalled over the process group so the `task`
# subprocess the app spawns at launch counts in. Quits with `q`.
cat > "$TMPROOT/drive.py" <<'PY'
import fcntl, os, pty, select, struct, subprocess, sys, termios, time

bin_path, warmup, idle = sys.argv[1], float(sys.argv[2]), float(sys.argv[3])
master, slave = pty.openpty()
# A pty inherited from a non-tty parent often reports 0x0, which panics
# ratatui on first draw. Force a sane 80x24 winsize.
winsz = struct.pack("HHHH", 24, 80, 0, 0)
fcntl.ioctl(slave, termios.TIOCSWINSZ, winsz)
proc = subprocess.Popen([bin_path], stdin=slave, stdout=slave, stderr=slave,
                        preexec_fn=os.setsid, close_fds=True)
os.close(slave)

def sample():
    # %CPU and RSS(KB) summed over the process group (app + task children).
    cpu = rss = n = 0
    try:
        out = subprocess.check_output(
            ["ps", "-o", "%cpu=,rss=,pgid=", "-g", str(proc.pid)],
            text=True, stderr=subprocess.DEVNULL)
    except subprocess.CalledProcessError:
        return None
    for line in out.splitlines():
        parts = line.split()
        if len(parts) < 3:
            continue
        try:
            cpu += float(parts[0]); rss += int(parts[1]); n += 1
        except ValueError:
            continue
    return (cpu, rss) if n else None

def drain(timeout):
    end = time.time() + timeout
    tail = b""
    while time.time() < end:
        r, _, _ = select.select([master], [], [], 0.05)
        if master in r:
            try:
                chunk = os.read(master, 65536)
                if not chunk:
                    break
                tail = (tail + chunk)[-4000:]
            except OSError:
                break
    return tail.decode("utf-8", "replace")

# Warmup: let bootstrap + first export + first render settle.
tail = drain(warmup)
if proc.poll() is not None:
    print("FAIL app exited before sampling (rc=%s)" % proc.returncode)
    print("--- app output tail ---")
    print(tail[-1500:])
    sys.exit(3)

cpus, rsss = [], []
end = time.time() + idle
while time.time() < end:
    s = sample()
    if s:
        cpus.append(s[0]); rsss.append(s[1])
    drain(0.5)

# Quit cleanly (q). Running outside the pty is enough for the metrics above.
try:
    os.write(master, b"q")
except OSError:
    pass
try:
    proc.wait(timeout=5)
except subprocess.TimeoutExpired:
    proc.kill(); proc.wait(timeout=5)
    print("WARN app did not quit on 'q'; killed")

if not cpus:
    print("FAIL no ps samples collected")
    sys.exit(3)
print("sampled %d windows: cpu_avg=%.2f cpu_max=%.2f rss_avg_kb=%d rss_max_kb=%d" % (
    len(cpus), sum(cpus) / len(cpus), max(cpus),
    sum(rsss) // len(rsss), max(rsss)))
PY

measure() { # measure LABEL CPU_MAX RSS_MAX KEY
  echo "==> $1 (warmup ${WARMUP}s, idle ${IDLE}s)"
  local out rc=0
  out=$(python3 "$TMPROOT/drive.py" "$BIN" "$WARMUP" "$IDLE") || rc=$?
  echo "  $out"
  if [ "$rc" -ne 0 ]; then
    echo "perf.sh: measurement failed for '$1'" >&2
    fail=1
    return
  fi
  local cpu_avg cpu_max rss_avg rss_max
  cpu_avg=$(printf '%s' "$out" | sed -n 's/.*cpu_avg=\([0-9.]*\).*/\1/p')
  cpu_max=$(printf '%s' "$out" | sed -n 's/.*cpu_max=\([0-9.]*\).*/\1/p')
  rss_avg=$(printf '%s' "$out" | sed -n 's/.*rss_avg_kb=\([0-9]*\).*/\1/p')
  rss_max=$(printf '%s' "$out" | sed -n 's/.*rss_max_kb=\([0-9]*\).*/\1/p')
  METRICS[$4]="$cpu_avg $cpu_max $rss_avg $rss_max"
  check "$1 idle %cpu (avg)" "$cpu_avg" "$2" "%"
  check "$1 idle rss (max)" "$rss_max" "$3" "KB"
}

# --- run 1: empty database ----------------------------------------------------
measure "empty DB" "$CPU_MAX" "$RSS_MAX" empty

EMPTY_OK=0
[ -n "${METRICS[empty]:-}" ] && EMPTY_OK=1

# --- seed a large database ------------------------------------------------------
# Taskwarrior import is far faster than N `task add` subprocesses. Stagger
# due dates so nothing lands on the same day; urgency/depends stay empty.
echo "==> seeding $TASKS pending tasks in $DATA_DIR"
python3 - "$DATA_DIR" "$TASKS" <<'PY'
import json, os, sys
data_dir, n = sys.argv[1], int(sys.argv[2])
tasks = [{
    "description": "perf seed task %05d" % i,
    "status": "pending",
    "entry": "20261101T000000Z",
    "due": "2026%02d%02dT120000Z" % (1 + (i // 28) % 12, 1 + i % 28),
    "priority": "M" if i % 3 else "L",
    "tags": ["perf"],
    "project": "perf",
} for i in range(n)]
with open(os.path.join(data_dir, "import.json"), "w") as f:
    json.dump(tasks, f)
PY
task import "$DATA_DIR/import.json" >/dev/null
rm -f "$DATA_DIR/import.json"

# --- run 2: large database ------------------------------------------------------
measure "seeded DB ($TASKS tasks)" "$LARGE_CPU_MAX" "$LARGE_RSS_MAX" seeded

SEEDED_OK=0
[ -n "${METRICS[seeded]:-}" ] && SEEDED_OK=1

# --- wall-clock summary -----------------------------------------------------------
# /usr/bin/time -l reports max resident set for the whole run; useful as a
# cross-check against the sampled RSS above. Power-user info, not budgeted.
echo "==> /usr/bin/time -l (wall clock, max RSS) --version sanity"
if /usr/bin/time -l "$BIN" --version >/dev/null 2>&1; then
  /usr/bin/time -l "$BIN" --version 2>&1 >/dev/null \
    | grep -E "maximum resident set size|real" \
    | sed 's/^/  /' || true
fi

# --- verdict + log ----------------------------------------------------------------
# Append a block to the log only when both measurements completed (budget
# FAILs still log). Aborted/incomplete runs leave no entry — that's the
# agreed policy; --no-log skips even completed runs.
RESULT=$([ "$fail" -eq 1 ] && echo FAIL || echo PASS)
if [ "$EMPTY_OK" = 1 ] && [ "$SEEDED_OK" = 1 ] && [ "$NO_LOG" = 0 ]; then
  read -r e_cpu_avg e_cpu_max e_rss_avg e_rss_max <<< "${METRICS[empty]}"
  read -r s_cpu_avg s_cpu_max s_rss_avg s_rss_max <<< "${METRICS[seeded]}"
  {
    printf '# %s script=%s commit=%s date=%s tag=%s dirty=%s rustc=%s bin=%s pwr=%s load1=%s\n' \
      "$RUN_TS" "$PERF_SCRIPT_VERSION" "$COMMIT_HASH" "$COMMIT_DATE" "$TAG" \
      "$DIRTY" "$RUSTC_VER" "$BIN_KIND" "$PWR" "$LOAD1"
    printf '# machine=%s/%s cores=%s macOS%s tasks=%s warmup=%ss idle=%ss\n' \
      "$MACH_CHIP" "$MACH_ARCH" "$MACH_CORES" "$MACH_OS" "$TASKS" "$WARMUP" "$IDLE"
    printf 'binary size=%sB budget=%sB\n' "$SIZE" "$SIZE_MAX"
    printf 'empty        cpu_avg=%s%% cpu_max=%s%% rss_avg=%sKB rss_max=%sKB budgets=%s%%/%sKB\n' \
      "$e_cpu_avg" "$e_cpu_max" "$e_rss_avg" "$e_rss_max" "$CPU_MAX" "$RSS_MAX"
    printf 'seeded%s cpu_avg=%s%% cpu_max=%s%% rss_avg=%sKB rss_max=%sKB budgets=%s%%/%sKB\n' \
      "$TASKS" "$s_cpu_avg" "$s_cpu_max" "$s_rss_avg" "$s_rss_max" "$LARGE_CPU_MAX" "$LARGE_RSS_MAX"
    printf 'result=%s\n\n' "$RESULT"
  } >> "$LOG_FILE" && echo "logged -> $LOG_FILE" || echo "perf.sh: could not write log $LOG_FILE" >&2
elif [ "$NO_LOG" = 1 ]; then
  echo "logging skipped (--no-log)"
else
  echo "not logged (incomplete measurements)"
fi

echo
if [ "$fail" -eq 1 ]; then
  echo "RESULT: FAIL -- one or more budgets exceeded (see above)."
  echo "  Tighten/adjust via PERF_* env vars or flags; see script header."
else
  echo "RESULT: PASS -- all budgets within limits."
  echo "  Numbers above are this machine's baseline; re-run after changes to spot regressions."
fi
exit "$fail"
