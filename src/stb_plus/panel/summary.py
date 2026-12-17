"""The build report as short lines for the panel: the verdict, the problems, the numbers.

Problems come first and in full, since they say what to fix and where (the road
conform's sentences name the stretch along the lap); the numbers follow.
"""

from __future__ import annotations

from typing import Any

MAX_PROBLEMS = 12
"""Problems listed in the panel; the rest are counted (all are in the report file)."""
COUNTS = (
    ("roadChunks", "road chunks"),
    ("edgeMeshes", "kerb and barrier meshes"),
    ("runoffMeshes", "run-off meshes"),
    ("scatterMeshes", "scatter meshes"),
    ("propsMeshes", "props meshes"),
)
"""Report counts shown under the verdict, with their names."""
WRAP_CHARS = 44
"""Characters per line of a wrapped message in Blender's sidebar at its default width."""
BUDGET_ROWS = (("drawCalls", "draw calls"), ("drawnTriangles", "drawn triangles"))
"""Budget rows shown as used of budget."""


def report_problems(report: dict[str, Any]) -> list[str]:
    """Every problem in a build report: the road conform's, the build's and the export's."""
    conform = report.get("conform") or {}
    export = report.get("export") or {}
    return [
        *conform.get("problems", []),
        *report.get("problems", []),
        *export.get("problems", []),
    ]


def plan_lines(problems: list[str]) -> list[str]:
    """The panel's lines when the road does not fit the physics, as soon as planning ends.

    The build goes on (the `.blend` is worth looking at), but the person knows now
    that it will fail, and where, rather than minutes later.
    """
    if not problems:
        return []
    lines = ["The road does not fit the physics; the build goes on so you can look:"]
    lines += problems[:MAX_PROBLEMS]
    if len(problems) > MAX_PROBLEMS:
        lines.append(f"... and {len(problems) - MAX_PROBLEMS} more")
    return lines


def report_lines(report: dict[str, Any]) -> list[str]:
    """The panel's lines for a finished build `report` (the build's JSON report)."""
    # Step 1: the verdict, then the problems that explain a failure.
    passed = bool(report.get("passed"))
    seconds = report.get("seconds", 0)
    lines = [f"{'Passed' if passed else 'Failed'} in {seconds} s"]
    problems = report_problems(report)
    lines += problems[:MAX_PROBLEMS]
    if len(problems) > MAX_PROBLEMS:
        lines.append(f"... and {len(problems) - MAX_PROBLEMS} more (see the report file)")
    # Step 2: what was built, and the draw cost against the preset's budget.
    lines += [f"{report[key]:,} {name}" for key, name in COUNTS if report.get(key)]
    export = report.get("export") or {}
    budget = export.get("budget") or {}
    rows = budget.get("rows") or {}
    for key, name in BUDGET_ROWS:
        if key in rows:
            row = rows[key]
            lines.append(f"{row['used']:,} of {row['budget']:,} {name} ({budget['preset']})")
    if export.get("folder"):
        lines.append(f"AC package: {export['folder']}/")
    return lines


def wrapped(text: str, width: int = WRAP_CHARS) -> list[str]:
    """`text` cut at spaces into lines of at most `width` (a longer word keeps its line)."""
    lines, line = [], ""
    for word in text.split():
        if line and len(line) + 1 + len(word) > width:
            lines.append(line)
            line = word
        else:
            line = f"{line} {word}" if line else word
    return [*lines, line] if line else lines
