"""One line saying which checks of a finished build failed, for the editor's status and console."""

from __future__ import annotations

from typing import Any

SHOWN_PER_GROUP = 3
"""Problems named per group before the rest are counted (`+N more`)."""
GROUP_SEPARATOR = "; "
"""Between groups in the line."""


def _group(name: str, problems: list[str]) -> str | None:
    """`name: first, second (+N more)` for a group's problems, or None when it has none."""
    if not problems:
        return None
    shown = ", ".join(str(problem) for problem in problems[:SHOWN_PER_GROUP])
    extra = len(problems) - SHOWN_PER_GROUP
    return f"{name}: {shown}" + (f" (+{extra} more)" if extra > 0 else "")


def failure_summary(report: dict[str, Any], report_name: str) -> str:
    """Names the failing checks of `report` (road fit, build checks, package checks).

    Ends with the report file's name, which holds everything.
    """
    groups = [
        _group("road fit", report.get("conform", {}).get("problems", [])),
        _group("checks", report.get("problems", [])),
        _group("package", report.get("export", {}).get("problems", [])),
    ]
    named = GROUP_SEPARATOR.join(group for group in groups if group)
    detail = named or "no check named a problem"
    return f"the build's checks failed ({detail}); full report: {report_name}"
