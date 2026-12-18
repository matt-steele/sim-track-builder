#!/usr/bin/env bash
# Runs the tests that need Blender (tests/blender/) inside the pinned headless Blender.
#   scripts/blender/test.sh [PYTEST ARGS...]
# Name test files (tests/blender/test_x.py) to run only those; with none named, all run.
# pytest is installed once into .blender/pytest-site/ (pure Python, so any host pip will
# do); Blender's own Python and numpy run the tests. BLENDER may name the binary.
set -euo pipefail
cd "$(dirname "$0")/../.."
site=.blender/pytest-site
if [[ ! -d "$site/pytest" ]]; then
  python -m pip install --quiet --disable-pip-version-check --target "$site" "pytest>=8.3"
fi
blender="${BLENDER:-$(scripts/blender/fetch.sh)}"
STB_PLUS_PYTEST_SITE="$PWD/$site" "$blender" -b --factory-startup --python-exit-code 1 \
  --python scripts/blender/run_tests.py -- "$@"
