"""The hand-kept list of fields the build reads (`READERS`) against what the stages read.

The build's outside-Blender stages run on each fixture through a document that notes
every field asked for, present or not. A field a stage reads that `READERS` does not
list fails here, so the import's report never calls a read field unused.
"""

from __future__ import annotations

import json
from collections.abc import Iterator, Mapping
from pathlib import Path
from typing import Any

import pytest

from builders import package_files, write_folder
from stb_plus.build import BuildChoices, planned, terrain_sources
from stb_plus.core import load_package
from stb_plus.core.source import FolderSource
from stb_plus.source import READERS
from stb_plus.source.fields import NESTED

FIXTURES = Path(__file__).resolve().parents[1] / "contract/fixtures"
DOCUMENTS = sorted(FIXTURES.glob("*/*.stb-intermediate.json"))
# why: the terrain's paint is ~30 s a fixture and reads the plan, not the document;
# its document read (the heightmap) goes through terrain_sources, which runs here.
NO_TERRAIN = BuildChoices(skip=frozenset({"terrain"}))


class Noting(dict[str, Any]):
    """A document (or one of its `NESTED` objects) that notes each field asked for."""

    def __init__(self, data: Mapping[str, Any], prefix: str, seen: set[str]) -> None:
        super().__init__(data)
        self.prefix, self.seen = prefix, seen

    def _note(self, key: object) -> None:
        self.seen.add(f"{self.prefix}{key}")

    def __getitem__(self, key: str) -> Any:
        self._note(key)
        return super().__getitem__(key)

    def __contains__(self, key: object) -> bool:
        self._note(key)
        return super().__contains__(key)

    def get(self, key: str, default: Any = None) -> Any:
        self._note(key)
        return super().get(key, default)

    def __iter__(self) -> Iterator[str]:
        for key in super().__iter__():
            self._note(key)
            yield key

    def items(self) -> Any:
        list(self)
        return super().items()

    def values(self) -> Any:
        list(self)
        return super().values()


def noting(document: Mapping[str, Any], seen: set[str]) -> Noting:
    """`document` noting reads into `seen`: top-level keys, and `key.sub` in NESTED objects."""
    wrapped = {
        key: Noting(value, f"{key}.", seen)
        if key in NESTED and isinstance(value, Mapping)
        else value
        for key, value in document.items()
    }
    return Noting(wrapped, "", seen)


def unlisted(seen: set[str]) -> list[str]:
    """Fields read but not in READERS (a NESTED object itself is only the way in)."""
    return sorted(path for path in seen if path not in NESTED and path not in READERS)


def stage_reads(path: Path, tmp_path: Path) -> set[str]:
    """Every document field the outside-Blender stages ask for while planning `path`."""
    seen: set[str] = set()
    document = noting(json.loads(path.read_text(encoding="utf-8")), seen)
    package = load_package(FolderSource(write_folder(tmp_path / "demo", package_files())))
    planned(document, package, NO_TERRAIN, terrain_sources(document, path.parent))
    return seen


@pytest.mark.parametrize("path", DOCUMENTS, ids=lambda p: p.parent.name)
def test_every_field_a_stage_reads_is_listed_in_readers(path: Path, tmp_path: Path) -> None:
    seen = stage_reads(path, tmp_path)
    assert "centreline.samples" in seen
    assert unlisted(seen) == [], "add these to stb_plus.source.READERS with the stage"


def test_a_read_of_an_unlisted_field_is_caught() -> None:
    seen: set[str] = set()
    document = noting({"sky": {}, "meta": {"closed": True}, "areas": []}, seen)
    # A stage that starts reading sky, areas and meta.closed (and probes for structures).
    _ = document.get("sky"), document["meta"]["closed"], list(document.items())
    _ = "structures" in document
    assert unlisted(seen) == ["areas", "sky", "structures"]
    assert unlisted({"meta", "meta.closed", "pitLane"}) == []
