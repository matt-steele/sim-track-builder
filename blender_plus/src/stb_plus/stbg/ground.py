"""The finished ground as triangles: what the terrain heightfield and road grid are sampled from.

`Geometry` collects the world triangles of the collision meshes while the handoff writes its
meshes, grouped by physics surface. `LayeredProbe` answers "what is highest under (x, z), and
which group is it" for a batch of points, which is all both grids need.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass, field

import numpy as np

from stb_plus.scatter.probe import GroundProbe
from stb_plus.stbg.constants import GROUND_ROLES, ROAD_ROLES

PROBE_BLOCK = 1 << 18
"""Points probed at once, so a large grid never builds one huge intermediate."""


@dataclass
class Geometry:
    """World triangles of the collision meshes by physics surface (manifest surface id)."""

    ground: dict[str, list[np.ndarray]] = field(default_factory=dict)
    """Every drivable surface's triangles, for the terrain heightfield."""
    road: dict[str, list[np.ndarray]] = field(default_factory=dict)
    """The road surfaces' triangles, for the road grid."""

    def add(self, surface: str, role: str, triangles: np.ndarray) -> None:
        """Adds `triangles` (n, 3, 3) of surface id `surface` and mesh `role` to its groups."""
        if role in GROUND_ROLES:
            self.ground.setdefault(surface, []).append(triangles)
        if role in ROAD_ROLES:
            self.road.setdefault(surface, []).append(triangles)


def stacked(groups: dict[str, list[np.ndarray]], order: Sequence[str]) -> list[np.ndarray]:
    """One (n, 3, 3) array per surface of `order`, empty for a surface with no triangles."""
    empty = np.zeros((0, 3, 3))
    return [np.concatenate(groups[name]) if groups.get(name) else empty for name in order]


class LayeredProbe:
    """The highest surface under each point, over several groups of triangles."""

    def __init__(self, groups: Sequence[np.ndarray]) -> None:
        """Indexes each group of triangles (n, 3, 3); an empty group never hits."""
        self.groups = [GroundProbe(tris) if len(tris) else None for tris in groups]

    def probe(self, x: np.ndarray, z: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        """(height, group) under each point: NaN and -1 where no group has a surface.

        Where groups overlap, the highest surface wins; the lowest group number wins a tie.
        """
        px, pz = np.asarray(x, dtype=np.float64).ravel(), np.asarray(z, dtype=np.float64).ravel()
        height = np.full(len(px), np.nan)
        which = np.full(len(px), -1, dtype=np.int64)
        for first in range(0, len(px), PROBE_BLOCK):
            block = slice(first, first + PROBE_BLOCK)
            height[block], which[block] = self._block(px[block], pz[block])
        return height, which

    def _block(self, px: np.ndarray, pz: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        """`probe` for one block of points."""
        height = np.full(len(px), -np.inf)
        which = np.full(len(px), -1, dtype=np.int64)
        for number, probe in enumerate(self.groups):
            if probe is None:
                continue
            found = probe.probe(px, pz).height
            better = np.isfinite(found) & (found > height)
            height[better], which[better] = found[better], number
        return np.where(which >= 0, height, np.nan), which
