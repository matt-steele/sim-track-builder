#!/usr/bin/env bash
# Cuts cargo-llvm-cov's per-file summary table (about 2,000 lines) down to what a failed
# coverage gate needs: the files with an untested function and the totals. Sourced by
# scripts/coverage.sh and scripts/tests/test-coverage.sh.

# Columns of the summary table: file name, missed functions, missed lines, line cover.
COVERAGE_COL_FILE=1
COVERAGE_COL_MISSED_FUNCTIONS=6
COVERAGE_COL_MISSED_LINES=9
COVERAGE_COL_LINE_COVER=10
# The fewest columns a data row of the table has; shorter lines are not table rows.
COVERAGE_MIN_COLUMNS=10

# Reads the summary table in file $1 and prints one line per file that has a function no
# test runs ("<file>: N untested function(s), M missed lines"), then the totals, then any
# error lines the tool printed. Prints nothing for input with no table and no errors.
coverage_digest() {
  awk -v file="$COVERAGE_COL_FILE" -v missed="$COVERAGE_COL_MISSED_FUNCTIONS" \
    -v lines="$COVERAGE_COL_MISSED_LINES" -v cover="$COVERAGE_COL_LINE_COVER" \
    -v columns="$COVERAGE_MIN_COLUMNS" '
    /^error/ { errors = errors $0 "\n"; next }
    NF < columns || $missed !~ /^[0-9]+$/ { next }
    $file == "TOTAL" {
      total = "TOTAL: " $missed " untested function(s), " $lines " missed lines, line coverage " $cover
      next
    }
    $missed > 0 { print $file ": " $missed " untested function(s), " $lines " missed lines" }
    END {
      if (total != "") print total
      printf "%s", errors
    }' "$1"
}
