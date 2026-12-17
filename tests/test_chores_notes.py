"""Chores: slice notes and decision log entries."""

from datetime import date

import pytest

from stb_plus.chores import ChoreError, add_decision, new_slice_note

TODAY = date(2026, 12, 17)
LOG = "# Decisions\n\n## Other: slice\n\n- **2026-12-16: old.** Why.\n"


def test_a_new_note_has_the_done_when_and_tickets(tmp_path):
    path = new_slice_note(tmp_path, "Chores: scripted delivery", "one command delivers", "T-93")
    assert path == tmp_path / "log/slices/chores-scripted-delivery.md"
    text = path.read_text()
    assert text.startswith("# Chores: scripted delivery\n")
    assert "**Done when:** one command delivers" in text
    assert "**Tickets:** T-93." in text


def test_a_note_is_never_overwritten_and_needs_a_done_when(tmp_path):
    new_slice_note(tmp_path, "Chores: x y", "done", "")
    with pytest.raises(ChoreError, match="exists"):
        new_slice_note(tmp_path, "Chores: x y", "done", "")
    with pytest.raises(ChoreError, match="done when"):
        new_slice_note(tmp_path, "Chores: other", " ", "")


def test_a_decision_opens_the_slice_heading_at_the_end(tmp_path):
    (tmp_path / "docs").mkdir()
    (tmp_path / "docs/DECISIONS.md").write_text(LOG)
    add_decision(tmp_path, "Chores: new slice", "plain text", TODAY)
    text = (tmp_path / "docs/DECISIONS.md").read_text()
    assert text.endswith("## Chores: new slice\n\n- **2026-12-17:** plain text\n")


def test_a_decision_joins_its_slice_section_and_keeps_bold_choices(tmp_path):
    (tmp_path / "docs").mkdir()
    (tmp_path / "docs/DECISIONS.md").write_text(LOG + "\n## Last: one\n\n- x\n")
    add_decision(tmp_path, "Other: slice", "new choice.** Because.", TODAY)
    lines = (tmp_path / "docs/DECISIONS.md").read_text().split("\n")
    at = lines.index("- **2026-12-16: old.** Why.")
    assert lines[at + 1] == "- **2026-12-17: new choice.** Because."
    assert lines[at + 2] == ""
    assert lines[at + 3] == "## Last: one"


def test_a_decision_needs_text(tmp_path):
    with pytest.raises(ChoreError):
        add_decision(tmp_path, "Chores: x y", "  ", TODAY)
