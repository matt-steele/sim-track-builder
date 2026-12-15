#!/usr/bin/env bash
# NFR-11: every Rust source file has at most 250 lines of code, matching the
# TypeScript lint rule (max-lines 250, skipping blank and comment lines).
# Usage: scripts/check-rust-file-size.sh  (run from the repository root)
set -euo pipefail
limit=250
status=0
# Count each file's code lines (not blank, not starting with //) and report any over the limit.
while IFS= read -r file; do
  lines=$(grep -cvE '^[[:space:]]*(//.*)?$' "$file" || true)
  if [ "$lines" -gt "$limit" ]; then
    echo "$file has $lines lines of code (limit $limit)"
    status=1
  fi
done < <(find crates -name '*.rs' -not -path '*/target/*')
exit $status
