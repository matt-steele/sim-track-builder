"""Every function must run in a test: reads coverage.py's JSON report and lists misses.

Coverage.py 7.6+ reports each function's covered statements. A function none of
whose statements ran is untested. Line coverage has its own floor (fail_under).

    python scripts/checks/function_coverage.py coverage.json
"""

from __future__ import annotations

import json
import sys
from collections.abc import Sequence
from pathlib import Path
from typing import Any

MODULE_LEVEL = ""
"""Key coverage.py uses for statements outside any function."""


def untested(report: dict[str, Any]) -> list[str]:
    """`file:function` for every function with statements but none covered."""
    missed = []
    for path, data in sorted(report["files"].items()):
        for name, summary in sorted(data.get("functions", {}).items()):
            counts = summary["summary"]
            if name != MODULE_LEVEL and counts["num_statements"] and not counts["covered_lines"]:
                missed.append(f"{path}:{name}")
    return missed


def main(argv: Sequence[str]) -> int:
    """Prints untested functions from the report at `argv[0]`; 1 if there are any."""
    report = json.loads(Path(argv[0]).read_text(encoding="utf-8"))
    missed = untested(report)
    for entry in missed:
        print(f"untested: {entry}")
    print(f"function coverage: {len(missed)} untested functions")
    return 1 if missed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
