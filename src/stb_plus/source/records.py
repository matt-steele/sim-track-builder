"""What the import puts in the scene, as plain records: curves, markers and images.

Every record carries the document item it came from (`record`, with the item's id), so
the scene holds every input; bulky per-point arrays become curve attributes instead.
Positions and vectors are already in Blender's frame (Z up).
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import numpy as np

from stb_plus.build import to_blender


@dataclass(frozen=True)
class SourceCurve:
    """One polyline with per-point attributes.

    Attributes:
        name: object name, `<kind> <id>`.
        kind: what it is (`centreline`, `kerb`, `wall`, `area`, `racing line`, ...).
        points: (n, 3) Blender positions.
        cyclic: whether the last point joins the first.
        attributes: per-point values by name, (n,) floats or ints, or (n, 3) vectors.
        record: the document item without the arrays that became attributes.

    """

    name: str
    kind: str
    points: np.ndarray = field(repr=False)
    cyclic: bool = False
    attributes: Mapping[str, np.ndarray] = field(default_factory=dict, repr=False)
    record: Mapping[str, Any] = field(default_factory=dict, repr=False)


@dataclass(frozen=True)
class SourceMarker:
    """One placed point: a grid slot, pit box, terrain point or structure.

    Attributes:
        name: object name, `<kind> <id or name>`.
        kind: what it is.
        location: Blender position (a structure's box centre, not its base).
        forward: Blender unit direction it faces, or None.
        size: full box extents (x, y, z) in metres for a box, or a sphere's radius in
            all three, or None for a plain marker.
        record: the document item.

    """

    name: str
    kind: str
    location: np.ndarray
    forward: np.ndarray | None = None
    size: tuple[float, float, float] | None = None
    record: Mapping[str, Any] = field(default_factory=dict, repr=False)


@dataclass(frozen=True)
class SourceImage:
    """One image input: values to store in the scene, or a file to reference.

    Attributes:
        name: image name.
        kind: `heightmap` or `aerial photo`.
        values: (rows, cols) float32, row 0 the southernmost, or None.
        path: a file beside the document to load, never packed, or None.
        record: the document item that describes it.

    """

    name: str
    kind: str
    values: np.ndarray | None = field(default=None, repr=False)
    path: Path | None = None
    record: Mapping[str, Any] = field(default_factory=dict, repr=False)


def position(point: Any) -> np.ndarray:
    """A kn5 `[x, y, z]` as a Blender position."""
    return to_blender(np.asarray(point, dtype=np.float64))


def positions(points: Any) -> np.ndarray:
    """kn5 points (n, 3) as Blender positions; an empty list gives (0, 3)."""
    return to_blender(np.asarray(points, dtype=np.float64).reshape(-1, 3))


def without(item: Mapping[str, Any], *keys: str) -> dict[str, Any]:
    """`item` without `keys` (the arrays that became attributes)."""
    return {key: value for key, value in item.items() if key not in keys}
