"""One override: the replacement mesh of one kn5 node, and the key that finds that node.

An override is keyed by the kn5 file and node name it replaces. Generated nodes keep
their names from build to build (an edge mesh's name carries its editor element id,
`polish_<kind>_<element>_...`), so the key finds the same node on every rebuild.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import NamedTuple

import numpy as np

from stb_plus.scene import VERTEX_WIDTH, joined_vertices

TRIANGLE = 3
"""Corners per kn5 face."""
UP_NORMAL = (0.0, 1.0, 0.0)
"""Normal given to a vertex that has none (one a person added by hand), kn5 frame."""
ALONG_TANGENT = (1.0, 0.0, 0.0)
"""Tangent given to a vertex that has none."""


class OverrideKey(NamedTuple):
    """Which node an override replaces: its `models.ini` file and its kn5 node name."""

    file: str
    node: str


@dataclass(frozen=True)
class Override:
    """The whole replacement mesh of node `key`: kn5 vertices (n, 11) and triangle corners."""

    key: OverrideKey
    vertices: np.ndarray = field(repr=False)
    indices: np.ndarray = field(repr=False)

    def __post_init__(self) -> None:
        """Checks the shapes, so a malformed edit stops here and not in the kn5 writer."""
        # Step 1: the vertices are whole kn5 vertices, and there is at least one triangle.
        if self.vertices.ndim != 2 or self.vertices.shape[1] != VERTEX_WIDTH:
            raise ValueError(f"override {self.key.node}: vertices are not (n, {VERTEX_WIDTH})")
        if len(self.indices) == 0 or len(self.indices) % TRIANGLE:
            raise ValueError(f"override {self.key.node}: indices are not whole triangles")
        # Step 2: every corner names a vertex.
        if int(self.indices.min()) < 0 or int(self.indices.max()) >= len(self.vertices):
            raise ValueError(f"override {self.key.node}: an index is outside its vertices")


def override_from_arrays(
    key: OverrideKey, parts: dict[str, np.ndarray], indices: np.ndarray
) -> Override:
    """An override from vertex `parts` (position, normal, uv, tangent) and triangle corners.

    A vertex added by hand has zero normal and tangent; it gets `UP_NORMAL` and
    `ALONG_TANGENT` so the kn5 never holds a vector the shader cannot normalise.
    """
    fixed = dict(parts)
    for name, default in (("normal", UP_NORMAL), ("tangent", ALONG_TANGENT)):
        values = np.array(parts[name], dtype=np.float32)
        values[~values.any(axis=1)] = default
        fixed[name] = values
    return Override(key, joined_vertices(fixed), np.asarray(indices, dtype=np.int32))
