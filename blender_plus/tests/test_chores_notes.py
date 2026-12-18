"""Chores: slice notes and decision log entries."""

from datetime import date

import pytest

from stb_plus.chores import ChoreError, add_decision, decisions_index, new_slice_note

TODAY = date(2026, 12, 17)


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


def test_a_decision_starts_the_slice_file_with_its_heading(tmp_path):
    path = add_decision(tmp_path, "Chores: new slice", "plain text", TODAY)
    assert path == tmp_path / "docs/decisions/chores-new-slice.md"
    assert path.read_text() == "# Chores: new slice\n\n- **2026-12-17:** plain text\n"


def test_a_decision_joins_its_slice_file_and_keeps_bold_choices(tmp_path):
    add_decision(tmp_path, "Other: slice", "old.** Why.", date(2026, 12, 16))
    add_decision(tmp_path, "Other: slice", "new choice.** Because.", TODAY)
    lines = (tmp_path / "docs/decisions/other-slice.md").read_text().split("\n")
    assert lines[2:4] == ["- **2026-12-16: old.** Why.", "- **2026-12-17: new choice.** Because."]


def test_the_index_lists_each_file_with_its_count(tmp_path):
    assert decisions_index(tmp_path) == []
    add_decision(tmp_path, "Other: slice", "one", TODAY)
    add_decision(tmp_path, "Other: slice", "two", TODAY)
    add_decision(tmp_path, "Last: one", "x", TODAY)
    assert decisions_index(tmp_path) == [
        "docs/decisions/last-one.md: Last: one (1)",
        "docs/decisions/other-slice.md: Other: slice (2)",
    ]


def test_a_decision_needs_text(tmp_path):
    with pytest.raises(ChoreError):
        add_decision(tmp_path, "Chores: x y", "  ", TODAY)
