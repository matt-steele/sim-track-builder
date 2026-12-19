#!/usr/bin/env bash
# The CI gates as data, so one local command (scripts/check-all.sh) can run exactly what
# CI runs and say pass or fail in a line each. Sourced by scripts/check-all.sh and
# scripts/tests/test-gates.sh, which also checks that every command here still appears
# in the CI workflows.

# Gates in the order they run: cheapest first, so a slip shows up in seconds.
GATES_FAST="fmt clippy file-size scripts test"
GATES_FULL="$GATES_FAST coverage exports"
# Gates that need more than the Rust toolchain. Each is named after the area of the
# project it covers (scripts/lib/areas.sh), and joins a run when that area changed.
# shellcheck disable=SC2034 # Read by scripts/check-all.sh and the tests.
GATES_EXTRA="godot web blender"
# How many lines of a failed gate's output to show.
GATE_TAIL_LINES="${GATE_TAIL_LINES:-30}"

# Prints the gate names for a mode (fast or full), space separated.
gate_names() {
  case "$1" in
    fast) echo "$GATES_FAST" ;;
    full) echo "$GATES_FULL" ;;
    *)
      echo "gate_names: unknown mode '$1' (fast or full)" >&2
      return 1
      ;;
  esac
}

# Prints the shell command for gate $1. $2 is a scratch folder for gates that write
# files (exports, Godot downloads). Each command line matches a step in
# .github/workflows/rust.yml or ci.yml.
gate_command() {
  local work=${2:-.}
  case "$1" in
    fmt) echo "cargo fmt --all --check" ;;
    clippy) echo "cargo clippy --workspace --all-targets -- -D warnings" ;;
    file-size) echo "scripts/check-rust-file-size.sh" ;;
    scripts) echo "scripts/lint-scripts.sh" ;;
    test) echo "cargo test --workspace" ;;
    coverage) echo "scripts/coverage.sh" ;;
    exports)
      echo "cargo build --release --bin stb-export --bin stb-validate" \
        "&& scripts/validate-exports.sh target/release $work/exports" \
        "&& scripts/check-broken-exports.sh target/release $work/exports/oval_right" \
        "&& scripts/time-export.sh target/release $work/export-timing"
      ;;
    godot)
      # STB_GODOT_BIN skips the download when a Godot binary is already at hand.
      echo "scripts/build-godot.sh release" \
        "&& bin=\${STB_GODOT_BIN:-\$(scripts/fetch-godot.sh \"\" $work/godot-app)}" \
        "&& mkdir -p $work/smoke" \
        "&& scripts/run-godot-tests.sh \"\$bin\" smoke $work/smoke" \
        "&& scripts/run-godot-tests.sh \"\$bin\" unit" \
        "&& scripts/time-edit.sh \"\$bin\"" \
        "&& scripts/check-addon-layers.sh" \
        "&& runtime=\$(scripts/fetch-godot.sh \"\" $work/godot-runtime runtime)" \
        "&& scripts/run-godot-tests.sh \"\$runtime\" runtime $work/runtime-check" \
        "&& scripts/run-godot-tests.sh \"\$runtime\" viewer $work/runtime-check"
      ;;
    # Track Polish's own gates (lint, types, limits, tests, Blender tests); its CI jobs add the
    # Windows, oldest-Python, byte-identity and visual-check jobs.
    blender) echo "cd blender_plus && python -m pip install -e \".[dev]\" && scripts/check-all.sh" ;;
    web) echo "npm ci && npm run lint && npm run typecheck && npm run test:coverage && npm run build && npm run size" ;;
    *)
      echo "gate_command: unknown gate '$1'" >&2
      return 1
      ;;
  esac
}

# Prints $1 (a comma or space separated gate list) one gate per line, failing on any
# name that is not a gate.
parse_gates() {
  local gate
  for gate in ${1//,/ }; do
    gate_command "$gate" >/dev/null || return 1
    echo "$gate"
  done
}

# Runs gate $1 quietly, keeping its output in $2/<gate>.log, and prints one line:
# "PASS <gate> (<seconds>s)" or "FAIL <gate> (<seconds>s, log: <file>)" followed by the
# end of the log. Returns the gate's status. $3 overrides the command (for tests).
run_gate() {
  local gate=$1 work=$2 command log started seconds status=0
  command=${3:-$(gate_command "$gate" "$work")} || return 2
  log="$work/$gate.log"
  started=$(date +%s)
  bash -c "set -euo pipefail; $command" >"$log" 2>&1 || status=$?
  seconds=$(($(date +%s) - started))
  if [ "$status" -eq 0 ]; then
    echo "PASS $gate (${seconds}s)"
  else
    echo "FAIL $gate (${seconds}s, log: $log)"
    tail -n "$GATE_TAIL_LINES" "$log" | sed 's/^/    /'
  fi
  return "$status"
}

# Runs the gates named in "$@" in order, in scratch folder $STB_CHECK_WORK, and prints a
# final count. Every gate runs even after a failure, so one pass lists everything to fix.
# Returns non-zero if any gate failed.
run_gates() {
  local gate failed=""
  for gate in "$@"; do
    run_gate "$gate" "$STB_CHECK_WORK" || failed="$failed $gate"
  done
  if [ -n "$failed" ]; then
    echo "FAILED:$failed"
    return 1
  fi
  echo "ALL PASSED: $*"
}
