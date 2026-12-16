#!/usr/bin/env bash
# Helpers for scripts/time-edit.sh: reading the EDIT_TIMING line that
# godot/tests/perf/edit_timing.gd prints, and holding one of its times against a budget.
# Sourced by scripts/time-edit.sh and scripts/tests/test-edit-timing.sh.

# The word the report line starts with.
EDIT_TIMING_PREFIX="EDIT_TIMING"

# Prints the EDIT_TIMING line in the log file $1; fails when there is none.
timing_line() {
  grep -m1 -- "^${EDIT_TIMING_PREFIX} " "$1"
}

# Prints the value of key $2 in the report line $1 (such as `map_edit_ms=21.6`),
# rounded up to whole milliseconds; fails when the key is missing or not a number.
timing_ms() {
  local line=$1 key=$2 word value
  for word in $line; do
    if [ "${word%%=*}" = "$key" ]; then
      value=${word#*=}
      # Whole part plus one for any fraction, so a time is never reported under budget by rounding.
      case "$value" in
        *[!0-9.]* | "" | .*) return 1 ;;
        *.*) echo $((${value%%.*} + 1)) ;;
        *) echo "$value" ;;
      esac
      return 0
    fi
  done
  return 1
}

# Judges $1 milliseconds against the budget $2 and the failure limit $3: prints
# `ok`, `warn` (over the budget) or `fail` (over the limit).
timing_verdict() {
  if [ "$1" -gt "$3" ]; then
    echo fail
  elif [ "$1" -gt "$2" ]; then
    echo warn
  else
    echo ok
  fi
}
