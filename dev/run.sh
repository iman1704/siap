#!/usr/bin/env bash
# Localised run: config + task database stay inside ./dev/.
# Usage: ./dev/run.sh [-- <cargo-run-args>]
set -euo pipefail

DEV_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(dirname "$DEV_DIR")"
CONFIG_DIR="$DEV_DIR/config"
DATA_DIR="$DEV_DIR/data"
TASKRC="$DEV_DIR/taskrc"

mkdir -p "$CONFIG_DIR/siap/themes" "$DATA_DIR"
printf 'data.location=%s\nconfirmation=no\n' "$DATA_DIR" > "$TASKRC"

export XDG_CONFIG_HOME="$CONFIG_DIR"
export TASKDATA="$DATA_DIR"
export TASKRC

echo "siap dev run (localised):" >&2
echo "  config: $CONFIG_DIR/siap/" >&2
echo "  taskdb: $DATA_DIR" >&2

cd "$ROOT"
exec cargo run -- "$@"
