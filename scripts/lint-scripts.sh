#!/usr/bin/env bash
# Lints every shell script under scripts/ with shellcheck and runs every script unit
# test (scripts/tests/test-*.sh), for CI and for local runs. Scripts and tests are found
# by name, so a new one is checked without being added to a list anywhere.
# Usage: scripts/lint-scripts.sh   (run from anywhere; needs shellcheck)
set -euo pipefail
cd "$(dirname "$0")/.."

# -x follows the `source` lines into scripts/lib.
find scripts -name '*.sh' -print0 | sort -z | xargs -0 shellcheck -x

status=0
for test in scripts/tests/test-*.sh; do
  # Keep going after a failure so one run reports every broken test file.
  "$test" || status=1
done
exit $status
