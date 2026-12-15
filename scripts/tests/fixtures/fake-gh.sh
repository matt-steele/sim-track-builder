#!/usr/bin/env bash
# A stand-in for `gh` in scripts/tests/test-gh-pr.sh. It answers `api <path> [options]`
# from files in $FAKE_GH_DIR and records every call in $FAKE_GH_DIR/calls.log.
# The file for a call is "<METHOD> <path>" with every character outside A-Za-z0-9 turned
# into "_" (GET is the default method). A missing file means "not found" (exit 1).
# Only the options the scripts use are understood: -X, --jq, -f and -F (both recorded).
set -euo pipefail
[ "${1:-}" = api ] || { echo "fake-gh: only 'api' is supported" >&2; exit 2; }
path=$2
shift 2
method=GET
filter=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    -X) method=$2 ;;
    --jq) filter=$2 ;;
    -f | -F) ;;
    *) echo "fake-gh: unknown option $1" >&2; exit 2 ;;
  esac
  # Record field values so tests can assert on what would be sent.
  case "$1" in -f | -F) echo "field $2" >>"$FAKE_GH_DIR/calls.log" ;; esac
  shift 2
done
echo "$method $path" >>"$FAKE_GH_DIR/calls.log"
file="$FAKE_GH_DIR/$(echo "$method $path" | tr -c 'A-Za-z0-9\n' '_')"
[ -f "$file" ] || { echo "fake-gh: Not Found ($method $path)" >&2; exit 1; }
if [ -n "$filter" ]; then
  jq -r "$filter" "$file"
else
  cat "$file"
fi
