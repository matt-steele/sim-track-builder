#!/usr/bin/env bash
# Runs every CI gate locally, one line each. Same commands as .github/workflows/ci.yml.
#   scripts/check-all.sh          all gates
#   scripts/check-all.sh --fast   skip the test suite and coverage
#   scripts/check-all.sh --list   print the gates and stop
# STB_PLUS_SKIP_SCENE_EXPORT=1 leaves the scene-export byte-identity test out of the
# blender-tests gate (CI runs it as its own parallel job).
set -uo pipefail
cd "$(dirname "$0")/.."
PY="${PYTHON:-python}"
COVERAGE_JSON="${COVERAGE_JSON:-.coverage.json}"

gates=(
  "lint|$PY -m ruff check ."
  "format|$PY -m ruff format --check ."
  "types|$PY -m mypy"
  "limits|$PY scripts/checks/limits.py src scripts tests"
  "licences|$PY scripts/checks/licences.py"
  "library|$PY scripts/checks/library.py"
  "reference|$PY scripts/checks/reference.py"
)
if [[ "${1:-}" != "--fast" ]]; then
  gates+=(
    "tests|$PY -m pytest --cov --cov-report=json:$COVERAGE_JSON --cov-report=term-missing:skip-covered"
    "functions|$PY scripts/checks/function_coverage.py $COVERAGE_JSON"
    "blender-tests|scripts/blender/test.sh ${STB_PLUS_SKIP_SCENE_EXPORT:+--ignore=tests/blender/test_scene_export.py}"
  )
fi
if [[ "${1:-}" == "--list" ]]; then
  printf '%s\n' "${gates[@]%%|*}"
  exit 0
fi

failed=0
for gate in "${gates[@]}"; do
  name="${gate%%|*}"
  command="${gate#*|}"
  if output="$(eval "$command" 2>&1)"; then
    echo "ok    $name"
  else
    echo "FAIL  $name"
    echo "$output" | tail -n 20 | sed 's/^/      /'
    failed=1
  fi
done
exit "$failed"
