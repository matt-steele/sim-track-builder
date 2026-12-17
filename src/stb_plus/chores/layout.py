"""The source layout table, printed from each category's own docstring.

Each folder under `src/stb_plus/` is a category whose `__init__.py` docstring starts
with one line saying what it is. Printing the table from those lines means a new
category never edits a shared table (the rows used to conflict on every merge).
"""

from __future__ import annotations

import ast
from pathlib import Path

SOURCE = Path("src/stb_plus")
"""The package folder, relative to the repository root."""


def category_summary(init: Path) -> str:
    """First paragraph of the module docstring in `init`, on one line; empty if none."""
    doc = ast.get_docstring(ast.parse(init.read_text(encoding="utf-8"))) or ""
    return " ".join(doc.split("\n\n")[0].split())


def layout_table(root: Path) -> list[str]:
    """Markdown table rows (path, summary) for every category under `src/stb_plus/`."""
    rows = ["| Path | What it is |", "| --- | --- |"]
    for init in sorted((root / SOURCE).glob("*/__init__.py")):
        path = init.parent.relative_to(root).as_posix()
        rows.append(f"| `{path}/` | {category_summary(init)} |")
    return rows
