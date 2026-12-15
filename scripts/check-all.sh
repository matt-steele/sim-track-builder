#!/usr/bin/env bash
# Runs the CI gates locally before a push, one line per gate, so a slip (formatting, a
# lint, an untested function) is caught in minutes here instead of a CI round trip.
# Output stays short on purpose: full logs go to a scratch folder, and only the end of a
# failed gate's log is printed.
# Usage: scripts/check-all.sh              the full set: fast gates, coverage, exports
#        scripts/check-all.sh --fast       fmt, clippy, file size, scripts, tests
#        scripts/check-all.sh --only a,b   just these gates
#        scripts/check-all.sh --with a,b   the chosen set plus these (godot, web)
#        scripts/check-all.sh --list       every gate and its command
# Environment: STB_CHECK_WORK   scratch folder (default: target/check-all)
#              STB_GODOT_BIN    a Godot binary for the godot gate (else the pinned one is fetched)
#              GATE_TAIL_LINES  lines shown from a failed gate's log (default 30)
# The visual golden check is left to CI, which is the only source of goldens.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/lib/gates.sh
. scripts/lib/gates.sh

usage="usage: $0 [--fast] [--only <gates>] [--with <gates>] [--list]"
mode=full only="" extra=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --fast) mode=fast ;;
    --only) only=${2:?$usage}; shift ;;
    --with) extra=${2:?$usage}; shift ;;
    --list)
      for gate in $GATES_FULL $GATES_EXTRA; do
        printf '%-10s %s\n' "$gate" "$(gate_command "$gate" '<work>')"
      done
      exit 0
      ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift
done

# Work out the gate list: --only replaces the mode's gates, --with adds to them.
gates=$(if [ -n "$only" ]; then parse_gates "$only"; else gate_names "$mode" | tr ' ' '\n'; fi)
[ -z "$extra" ] || gates="$gates
$(parse_gates "$extra")"

# An absolute scratch folder, because the Godot smoke test resolves paths from its project.
STB_CHECK_WORK="${STB_CHECK_WORK:-target/check-all}"
mkdir -p "$STB_CHECK_WORK"
STB_CHECK_WORK="$(cd "$STB_CHECK_WORK" && pwd)"
export STB_CHECK_WORK
# shellcheck disable=SC2086 # Gate names are single words; splitting them is intended.
run_gates $gates
