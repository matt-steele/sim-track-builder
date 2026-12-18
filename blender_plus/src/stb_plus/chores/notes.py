"""Slice notes and decision log entries, written in the shape every slice uses.

`log/slices/<slug>.md` holds one slice's done-when line, tickets, stack and status;
`docs/decisions/<slug>.md` holds one slice's reversible choices, each a dated bullet.
Both are plain Markdown that threads keep editing by hand afterwards.
"""

from __future__ import annotations

from datetime import date
from pathlib import Path

from stb_plus.chores.names import ChoreError, check_slice_name, slice_slug

SLICES_DIR = Path("log/slices")
"""Folder of slice notes, relative to the repository root."""
DECISIONS_DIR = Path("docs/decisions")
"""Folder of decision files, one per slice, relative to the repository root."""
BOLD = "**"
"""Markdown bold marker; a decision's date and choice are bold."""
NOTE_TEMPLATE = """# {name}

**Done when:** {done_when}

**Tickets:** {tickets}.

**Stack:** not opened yet.

## What changed

## Status

## Next
"""
"""Starting text of a slice note; the thread fills in the sections."""


def new_slice_note(root: Path, name: str, done_when: str, tickets: str) -> Path:
    """Creates `log/slices/<slug>.md` under `root` and returns its path.

    Raises ChoreError for a bad name, an empty done-when line or an existing note
    (a slice is started once; edit the note instead).
    """
    # Step 1: the name and done-when line are what every later chore relies on.
    name = check_slice_name(name)
    if not done_when.strip():
        raise ChoreError("a slice needs a one-line 'done when'")
    # Step 2: never overwrite a note another thread may be keeping.
    path = root / SLICES_DIR / f"{slice_slug(name)}.md"
    if path.exists():
        raise ChoreError(f"{path} exists already; edit it instead")
    path.parent.mkdir(parents=True, exist_ok=True)
    text = NOTE_TEMPLATE.format(
        name=name, done_when=done_when.strip(), tickets=tickets.strip() or "none"
    )
    path.write_text(text, encoding="utf-8")
    return path


def add_decision(root: Path, name: str, text: str, today: date) -> Path:
    """Appends a dated decision to the slice's own file, `docs/decisions/<slug>.md`.

    The file is created with the slice's name as its heading on the first decision.
    One file per slice means parallel slices never edit the same file. Raises
    ChoreError for a bad name or empty text.
    """
    # Step 1: check the inputs and build the bullet in the log's own shape.
    name = check_slice_name(name)
    if not text.strip():
        raise ChoreError("a decision needs text: choice, alternatives, why")
    # why: text written as "choice.** Alternatives ..." bolds the choice, as the log does.
    text = text.strip()
    bold = "" if BOLD in text else BOLD
    bullet = f"- {BOLD}{today.isoformat()}:{bold} {text}"
    # Step 2: add to the slice's file, or start it with the slice's name as heading.
    path = root / DECISIONS_DIR / f"{slice_slug(name)}.md"
    path.parent.mkdir(parents=True, exist_ok=True)
    body = path.read_text(encoding="utf-8").rstrip("\n") if path.exists() else f"# {name}\n"
    path.write_text(f"{body}\n{bullet}\n", encoding="utf-8")
    return path


def decisions_index(root: Path) -> list[str]:
    """One line per decision file: its path, heading and number of decisions."""
    lines = []
    for path in sorted((root / DECISIONS_DIR).glob("*.md")):
        text = path.read_text(encoding="utf-8").split("\n")
        title = text[0].removeprefix("# ")
        count = sum(1 for line in text if line.startswith("- "))
        lines.append(f"{path.relative_to(root).as_posix()}: {title} ({count})")
    return lines
