"""The build record in a saved .blend: it round-trips and refuses what it did not write."""

from __future__ import annotations

from pathlib import Path

import pytest

from stb_plus.build import BuildChoices
from stb_plus.panel import (
    BuildInputs,
    BuildRecord,
    RecordError,
    export_command,
    moved,
    parse_record,
    record_json,
)

INPUTS = BuildInputs(Path("a.json"), Path("a_ac.zip"), Path("out/a.blend"), Path("terrain"))
CHOICES = BuildChoices(region="arid", preset="low", skip=frozenset({"props", "scatter"}))


def test_record_round_trips() -> None:
    """Every field comes back, the stages in a fixed order."""
    record = BuildRecord(INPUTS, CHOICES, bake=False)
    assert parse_record(record_json(record)) == record


def test_record_without_terrain_or_preset() -> None:
    """The optional parts stay None."""
    record = BuildRecord(
        BuildInputs(Path("a.json"), Path("a.zip"), Path("a.blend")), BuildChoices()
    )
    again = parse_record(record_json(record))
    assert again.inputs.terrain is None
    assert again.choices.preset is None


@pytest.mark.parametrize("text", ["", "{", "[]", '{"version": 1}', '{"version": 9}'])
def test_record_refuses_what_it_did_not_write(text: str) -> None:
    """Empty, broken, wrong-shaped and other-version records raise RecordError."""
    with pytest.raises(RecordError):
        parse_record(text)


def test_moved_swaps_the_files() -> None:
    """A record can name another document and package; unnamed ones are kept."""
    record = BuildRecord(INPUTS, CHOICES)
    swapped = moved(record, Path("b.json"), None)
    assert swapped.inputs.document == Path("b.json")
    assert swapped.inputs.package == INPUTS.package
    assert moved(record, None, Path("b.zip")).inputs.package == Path("b.zip")


def test_export_command_names_the_blend() -> None:
    """The command that repeats Bake and export is the export script and the .blend."""
    assert export_command(Path("out/my track.blend")) == (
        "scripts/blender/export.sh 'out/my track.blend'"
    )
