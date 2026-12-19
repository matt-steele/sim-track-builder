"""Which document fields the build reads, so the import can show the ones nothing reads.

`READERS` is maintained by hand: a stage that starts reading a field adds it here, and
the import's report then stops listing it as unused. Paths are top-level keys, or
`key.sub` one level into an object.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

READERS: Mapping[str, str] = {
    "schema": "read",
    "meta.trackId": "export",
    "meta.closed": "road",
    "meta.lapLengthM": "edges",
    "meta.direction": "props",
    "meta.details": "scatter",
    "centreline.samples": "road",
    "elements": "props",
    "kerbs": "edges",
    "walls": "edges",
    "grid.slots": "markings",
    "timing.gates": "markings",
    "pitLane.path": "markings",
    "racingLine": "wear",
    "scenery": "scatter",
    "decor": "scatter",
    "physics.meshes": "road",
    "physics.heightToleranceM": "road",
    "terrain.heightmap": "terrain",
    "terrain.relief": "terrain",
    "terrain.points": "terrain",
    "terrain.curves": "terrain",
}
"""Field path to the first stage that reads it."""

OPTIONAL = (
    "elements",
    "kerbs",
    "walls",
    "areas",
    "pitLane",
    "grid",
    "timing",
    "terrain",
    "sky",
    "scenery",
    "physics",
    "structures",
    "aerialPhoto",
    "racingLine",
)
"""Top-level fields a document may leave out."""

NESTED = ("meta", "centreline", "pitLane", "grid", "timing", "terrain", "physics")
"""Objects whose fields are listed one by one (the rest are read or unused whole)."""


@dataclass(frozen=True)
class FieldUse:
    """The document's fields split by use.

    Attributes:
        read: present fields some stage reads, with that stage.
        unused: present fields no stage reads yet (still imported into the scene).
        absent: optional top-level fields the document leaves out.

    """

    read: Mapping[str, str]
    unused: tuple[str, ...]
    absent: tuple[str, ...]


def present(document: Mapping[str, Any]) -> list[str]:
    """The document's field paths: top-level keys, and one level into `NESTED` objects."""
    paths = []
    for key, value in document.items():
        if key in NESTED and isinstance(value, Mapping) and value:
            paths += [f"{key}.{sub}" for sub in value]
        else:
            paths.append(key)
    return paths


def field_use(document: Mapping[str, Any]) -> FieldUse:
    """Which of the document's fields are read, which are not yet, which are absent."""
    paths = present(document)
    read = {path: READERS[path] for path in paths if path in READERS}
    unused = tuple(path for path in paths if path not in READERS)
    absent = tuple(key for key in OPTIONAL if key not in document)
    return FieldUse(read, unused, absent)
