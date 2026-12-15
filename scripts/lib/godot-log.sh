#!/usr/bin/env bash
# Helpers that judge a headless Godot run by its output as well as its exit code (B-10).
# Godot prints a script or engine error and carries on, so a run can exit 0 and say
# "SMOKE OK" while a line like "SCRIPT ERROR: Invalid call" scrolls past. Sourced by
# scripts/run-godot-tests.sh and scripts/tests/test-godot-log.sh.

# Lines that mean something went wrong, as an extended regular expression: Godot's
# script errors, engine errors, parse errors, calls to missing functions, and the
# window warning that showed a test opening a real window.
GODOT_ERROR_PATTERN='SCRIPT ERROR|^ERROR:|USER ERROR|Parse Error|Nonexistent function|Invalid call|Window spawned at invalid position'

# The file of error lines a run may print (regexes, # comments), next to the Godot tests.
GODOT_ALLOWED_FILE="${GODOT_ALLOWED_FILE:-$(dirname "${BASH_SOURCE[0]}")/../../godot/tests/expected-engine-errors.txt}"

# Prints every error line in the log file $1 that is not allowed (empty when it is clean).
godot_error_lines() {
  local found allowed
  found=$(grep -E -- "$GODOT_ERROR_PATTERN" "$1" || true)
  [ -n "$found" ] || return 0
  # Allowed patterns without comments or blank lines; a missing file allows nothing.
  allowed=$(grep -vE '^[[:space:]]*(#|$)' "$GODOT_ALLOWED_FILE" 2>/dev/null || true)
  if [ -z "$allowed" ]; then
    echo "$found"
    return 0
  fi
  echo "$found" | grep -vE -f <(echo "$allowed") || true
}

# Judges a finished run: $1 is the log file, $2 the Godot exit status. Prints the
# offending lines on stderr and returns non-zero when the status is not 0 or the
# log holds any error line.
godot_judge() {
  local log=$1 status=$2 errors
  errors=$(godot_error_lines "$log")
  if [ -n "$errors" ]; then
    {
      echo "Godot printed errors during the run:"
      echo "$errors"
    } >&2
    return 1
  fi
  if [ "$status" -ne 0 ]; then
    echo "Godot exited with status $status" >&2
    return 1
  fi
  return 0
}

# Runs a Godot command line, copying its output to the terminal and to $1, then
# judges it. Usage: godot_run_checked <log file> <godot> [godot arguments...]
godot_run_checked() {
  local log=$1 status
  shift
  "$@" 2>&1 | tee "$log"
  status=${PIPESTATUS[0]}
  godot_judge "$log" "$status"
}
