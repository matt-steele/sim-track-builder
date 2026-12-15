#!/usr/bin/env bash
# NFR-11: every Rust source file stays under 250 lines, matching the TypeScript lint rule.
# Usage: scripts/check-rust-file-size.sh  (run from the repository root)
set -euo pipefail
limit=250
status=0
# Check each Rust file under crates/ and report every one over the limit.
while IFS= read -r file; do
  lines=$(wc -l < "$file")
  if [ "$lines" -gt "$limit" ]; then
    echo "$file has $lines lines (limit $limit)"
    status=1
  fi
done < <(find crates -name '*.rs' -not -path '*/target/*')
exit $status
