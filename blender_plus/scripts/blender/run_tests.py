"""Blender entry point for the tests that need Blender (see scripts/blender/test.sh).

    blender -b --factory-startup --python-exit-code 1 \
        --python scripts/blender/run_tests.py -- [PYTEST ARGS]

Puts the repository's `src`, `tests` and `scripts` and the pytest install named by
`STB_PLUS_PYTEST_SITE` on the path, after Blender's own packages (so Blender's numpy
is the one used), then runs pytest on the test files or folders named in the
arguments, or on all of `tests/blender/` when none is named (options such as `-k`
narrow either). Exits 1 when a test fails.
"""

from __future__ import annotations

import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
"""The repository checkout."""
SITE_VARIABLE = "STB_PLUS_PYTEST_SITE"
"""Environment variable naming the folder pytest was installed into."""


def main() -> int:
    """Runs pytest on the named tests (else tests/blender) with the arguments after `--`."""
    sys.path[:0] = [str(ROOT / "src"), str(ROOT / "tests"), str(ROOT / "scripts")]
    sys.path.append(os.environ[SITE_VARIABLE])
    import pytest  # noqa: PLC0415  why: only importable once the site is on the path

    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    # why: the project's addopts leave tests/blender out of the host run; replace them here.
    options = [
        "-o",
        "addopts=-q --strict-markers",
        "-p",
        "no:cacheprovider",
        "--rootdir",
        str(ROOT),
    ]
    # why: a named file alone runs in seconds; the whole folder takes about ten minutes.
    named = [arg for arg in argv if not arg.startswith("-") and (ROOT / arg).exists()]
    where = [] if named else [str(ROOT / "tests/blender")]
    return int(pytest.main([*options, *where, *argv]))


sys.exit(main())
